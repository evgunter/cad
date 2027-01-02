//! **The C2 certificate for a rung-3 fitted cache** — all three limbs,
//! always (OQ2: no staging, hull bounds are an entry requirement).
//!
//! A marched-and-fitted carrier has no closed form on either side of
//! the comparison, so "certified residual ≤ ε" has to answer three
//! separate questions. This module answers all of them before a cache
//! can reach an at-rest body, and refuses typed for each separately —
//! the acceptance suite plants a corruption that trips each limb alone.
//!
//! # Limb 1 — on-locus residual (nearness)
//!
//! At the fixed [`CERT_SAMPLES`] schedule over the carrier's parameter
//! span:
//!
//! - **analytic operand**: the within-band reader's measured miss
//!   ([`crate::within_band::MissMeter`]), the station's distance from
//!   the surface read from below, through `SectionLimbRead::OnLocus`;
//! - **NURBS operand**: limb 2's bound holds at every parameter, a
//!   sample's too, so nothing is sampled of a carrier that it clears.
//!   Where it refuses, the carrier's own distance from the chart at the
//!   schedule, read at its foot (`SectionLimbRead::OnLocusFoot`), names
//!   the refusal ([`off_the_chart`]).
//!
//! # Limb 2 — sup-norm honesty (between the samples)
//!
//! A sampled max is not a bound, and a marched-and-fitted curve lies
//! about the locus *precisely between samples*. Two mechanisms, one per
//! operand kind, both convexity facts about control coefficients in
//! C9's certification arithmetic (no evaluation; the analytic arm's one
//! root is of a bound, its lever's, and a cone's sine and cosine are
//! taken once of its crossed angle):
//!
//! - **analytic**: the edge certificate's one reader
//!   ([`crate::pcurve_cache::limb2_offset_sup`]): the surface's
//!   canonical form, its coefficients enclosures built at the lane
//!   scalar, composed along the carrier's net in the surface's frame and
//!   converted to a distance in metres per part, a cone read as the
//!   double cone a section of carriers meets (C5).
//! - **NURBS**: `sup_t |S(P(t)) − C(t)|`, the certificate of the
//!   chart's pcurve row ([`ImageOnChart`]), bounded by the
//!   **tensor-product Bernstein composition**
//!   (`geom_core::spline::compose::tensor`, M5 PR 7b): the difference
//!   is enclosed as ONE composite whose ring coefficients are hulled
//!   per span, so the cancellation that is the whole content of
//!   `S(P(t)) = C(t)` survives into the bound. Every coefficient is a
//!   certification enclosure; nothing is sampled.
//!
//!   This replaced PR 7's per-span first-order enclosure
//!   (`rad_C + |C(m) − S(P(m))| + rad_S`), which was sound but scaled
//!   like the *span width*: the two variation radii each bounded a
//!   real motion of the curve across its span and their near-perfect
//!   cancellation was thrown away by enclosing them separately — on
//!   the M5 wall fixture it reported ~1e-2 m where the true residual
//!   is ~1e-10 m, and reaching ε would have needed tens of thousands
//!   of spans. The composite tracks the residual's own scale (the
//!   tensor module's rustdoc carries the derivation note for why
//!   composition-then-hull keeps what hull-then-difference loses),
//!   which is what retired the plane×NURBS arm — see the C5 table's
//!   `(Plane, Nurbs)` note for the retirement record.
//!
//! Either composite is **subdivided until it decides** ([`subdivide`]);
//! the rule is C2's paragraph in `crates/geom-brep/README.md`.
//!
//! # Limb 3 — the uniqueness tube (branch selection, made real)
//!
//! D2's "the branch of S₁∩S₂ through the witness" is only
//! checkable if branch-uniqueness near the cache is **proved**. Over a
//! chain of boxes covering the carrier with certified radius ρ — in the
//! chart form, the pcurve's windows over runs of its spans, or one per
//! span where the certificate records [`ChartLayout::Spans`], padded
//! along each axis by ρ over that axis's chart speed, the pad
//! [`SsiTube::Chart`] records —
//! this module proves what the enclosures actually support — stated exactly,
//! because a slightly-too-strong claim here is the one that would
//! matter:
//!
//! > On each box `B`, enclose limb 3's graph quantity (analytic pair,
//! > [`super::enclose::graph_quantity`]) or the chart form
//! > `∇φ·e⊥ / ‖chart stretch‖` (plane×NURBS). Suppose the enclosure
//! > excludes zero. Take two solutions `x`, `y` in one slice
//! > `{e·x = c} ∩ B`: the mean value theorem along the segment joining
//! > them (which lies in `B`, a convex box) gives `∇f₁(ξ₁)·(x − y) = 0`
//! > and `∇f₂(ξ₂)·(x − y) = 0` at two points of it, so
//! > `(∇f₁(ξ₁) × ∇f₂(ξ₂))·e = 0`. The quantity enclosed is that one,
//! > its two gradients read at independent points of `B`; where both
//! > forms are quadratic the two points are the segment's midpoint and
//! > it is read at one. So each slice holds **at most one** solution,
//! > and the solution set in `B` is a graph over the `e` axis: no
//! > branch point, no loop, no second sheet **at the same `e`-level**.
//!
//! It is a convexity/mean-value argument over the enclosure, not a bare
//! appeal to the implicit function theorem (which is local and would
//! not, by itself, cover the whole box). A graph is not yet one arc: a
//! second arc beside the first along `e`, leaving through the box's
//! sides, passes the slice argument. The solution set in the chain is
//! one arc spanning the carrier, and limb 3 proves it at every door
//! ([`super::one_arc`]): each box holds one piece, consecutive boxes
//! share it, and it reaches both ends of the carrier. A chain that ends
//! at a node (C2's node end) ends in the node's own box instead, whose
//! claim is the node's reading and which holds the node's other arcs
//! too, meeting at the node: there the one arc is the chain's up to
//! the node's box. A search banks
//! every cell of a tube as accounted ([`super::exhaust`]); what lies
//! outside every tube is that pass's to exclude or refuse.
//!
//! On the ℝ³ arm the chain is limb 3's own cover of the carrier
//! ([`CoverBase`]): at a rung, a box wider than the rung that is no
//! graph padded by it is halved, under the crate's stop rule. The
//! carrier is read and never refitted. The certificate records the
//! tube, the widest rung that proves; a carry asks the narrowest that
//! proves one arc over its own cover, which a pad and a winding are
//! read off, and records it beside the tube ([`SsiTube::Spatial`],
//! [`narrow_rung`]).
//!
//! Which rung speaks when none certifies is [`limb_three`]'s: the
//! narrowest probed, as the most specific reading of the carrier.
//!
//! An enclosure that **straddles** zero proves no bound, so it is never
//! read as a margin of `0`: [`tube_transversality`] decides both of its
//! ends, and it escalates, typed, never retried, unless the whole
//! enclosure lies inside the zero band. Two branches passing within the
//! band of each other is a genuine sliver of the operand pair, where
//! F6's ladder says escalate; a two-point range wider than the
//! crossing's own can also straddle where the cover's halving stops
//! first, and the enclosure's remaining slack can straddle too; each is
//! decided the same way. A sliver decided — a lower bound or a whole
//! enclosure inside the zero band — refuses `TubeStraddles` toward C7.
//!
//! # The witness is unchanged
//!
//! `witness = carrier(mid)` (`WitnessMidpoint`), minted by the
//! constructing op from the cache this schedule sees. S2 stays
//! discharged; nothing about the witness contract moves at rung 3.

use geom_core::work::OnceHere;

use geom::{Curve3, NurbsCurve2, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_core::decision::{Decision, Escalation};
use geom_core::descent::{Descent, Stop};
use geom_core::interval::{certified_hi, certified_lo, max_bound};
use geom_core::spline::algebra::{dehomogenize, range_grid_points};
use geom_core::spline::compose::{CurveCertData, tensor};
use geom_core::spline::{KnotVector, RingRefinement, split_restrict};
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{
    Band, Bounds, CertifiedBounds, CertifiedEnclosure, Decide, Decided, DistanceFloor, Ends,
    Indeterminate, Interval, Margin, MarginDiag, Real, SettledSign, Sign, SpanLocate as _, Vec3,
};

use crate::carrier_net::SpanParam;
use crate::certify::CertCheck;
use crate::certify::{CERT_SAMPLES, sample_param};
use crate::dihedral::{decide_positive, decide_reported};
use geom_core::k_stats::{Apart, decide_apart, straddle};

use crate::chart_cover::laps::NetClosure;

use super::enclose::{
    Box3, ChartMargin, ChartPhi, Clearance, NurbsBoxes, UvWindow, chart_transverse_margin,
    graph_quantity, tube_margin, zero_free_lower_bound,
};
use super::exhaust::UvRect;
use super::one_arc::{ChainEnd, Shortfall, dominant_axis, one_arc, one_arc_r3, refuses_an_end};
use super::refine::{RefusedResidual, RoundMargin};
use super::section::BandVerdict;
use super::{SsiError, SsiOperand};

geom_core::decisions! {
    /// What the section certificate's three limbs read.
    pub enum SectionLimbRead {
        /// A sample is on both surfaces.
        OnLocus,
        /// A sample's foot on a chart is on the sample: what names a
        /// refusal of limb 2 there.
        OnLocusFoot,
        /// A stopped foot shows the carrier on the surface.
        ImageMissTell,
        /// The carrier stays on an analytic surface between samples.
        HullSup,
        /// The carrier is on an analytic surface at a break.
        HullValue,
        /// The carrier stays on a chart between samples.
        HullSupChart,
        /// The carrier is on a chart at a break.
        HullValueChart,
        /// The image misses the carrier.
        WallImageMiss,
        /// The carrier is off the wall.
        WallImageOffWall,
        /// The image is inside the chart's domain.
        ChartDomain,
        /// The tube holds one arc.
        TubeOneArc,
        /// A cone's apex is off its partner.
        ApexOnPartner,
        /// The surfaces cross all along the tube.
        TubeTransversality,
        /// The crossing's enclosure straddles the band.
        ///
        /// **Limb 3's straddle row**: a transversality enclosure
        /// that does not clear the band but reaches past it, its
        /// two ends decided on either side of the band
        /// ([`geom_core::k_stats::straddle`]). It proves no bound,
        /// so it is the tube's failure to read the crossing, not a
        /// reading in the band.
        TubeTransversalityStraddle,
        /// One end of an enclosure that holds zero.
        ///
        /// **Limb 3's enclosure ends**: the far end of an enclosure
        /// whose near end does not clear the band, and each end of
        /// one that holds zero, decided one at a time. An end left
        /// inside the escalation band escalates under this name, so
        /// that escalation too reads as the tube's failure to read
        /// the crossing ([`tube_enclosure_undecided`]).
        TubeTransversalityStraddleEnd,
    }
}

/// The **largest** tube radius tried, as a fraction of the caller's
/// named extent. The ladder halves from here.
pub const SSI_TUBE_RADIUS_MAX: f64 = 1.0 / 8.0;

/// How many halvings the ladder tries before giving up. The last rung
/// is `SSI_TUBE_RADIUS_MAX · 2^−(SSI_TUBE_RUNGS−1)` of the extent.
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`):
/// a ladder that spends them gives way to another layout of the tube or a
/// finer grade at a node, and in the boundary pass to another reading of a
/// side's stretch (`super::boundary`).
// work-bound: construction — another layout of the tube, a finer grade or another reading of a side's stretch is taken
pub const SSI_TUBE_RUNGS: usize = 20;

/// The absolute floor on the tube radius, as a multiple of ε: below
/// this the tube could not contain the carrier's own certified
/// residual, so there is nothing left to prove.
pub const SSI_TUBE_RADIUS: f64 = 8.0;

/// The certified tube radius is **searched**, not fixed, and the reason
/// is load-bearing rather than an optimization.
///
/// A tube proves one-arc-ness over a *neighborhood*; how wide a
/// neighborhood is a property of the operand pair, not a constant. A
/// tube pinned at a few ε would be technically valid and practically
/// useless: the exhaustiveness accounting counts a cell as "accounted"
/// only when the cell lies **inside** a tube box, so an ε-wide tube
/// forces the subdivision to refine every cell along the locus down to
/// ε — a number of cells linear in `locus length / ε`, which at
/// ε = 1e-9 is not a computation, it is a hang. Searching for the
/// widest radius the graph criterion certifies makes the accounting
/// terminate at the geometry's own scale, and it reports a *stronger*
/// theorem (uniqueness over a wider region) for free.
///
/// The ladder is a fixed geometric sequence tried in a fixed order
/// (D9): no value branch chooses it, the first rung that certifies
/// wins, and if none does the operation refuses typed rather than
/// shipping a carrier whose component-selection claim is unproved.
pub(crate) fn tube_ladder(extent: f64, band: Band) -> impl Iterator<Item = f64> {
    let floor = SSI_TUBE_RADIUS * band.zero();
    (0..SSI_TUBE_RUNGS).filter_map(move |k| {
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        let r = SSI_TUBE_RADIUS_MAX * extent / (2.0f64).powi(k as i32);
        if r >= floor { Some(r) } else { None }
    })
}

/// How many spans the box chain of limb 3 cuts a spline carrier into
/// ([`cert_grid`]), the chart arm's grid over a closed form
/// ([`chart_grid`]), and per turn of its angle the analytic reader's
/// first cut of a closed form (`pcurve_cache::closed_form_grid`). More
/// spans ⇒ tighter hulls and a tighter tube, at linear cost. The
/// grid's points are a **structure** choice, not a decision; the
/// refinement they schedule is made inside the certificate, so it is
/// held as homogeneous enclosures in the ring (C6: [`refined_net`],
/// `CurveCertData::with_breaks`).
// work-bound: unspendable — every span is read, and the tube and the hulls turn on how many
pub const SSI_CERT_SPANS: usize = 32;

/// **How a chart tube's chain is laid over its pcurve's spans**
/// ([`SsiTube::Chart`], [`chart_tube`]): the layout that proved the
/// certificate, which every reader rebuilds, so the region proved is
/// the region banked.
///
/// Limb 3 lays [`ChartLayout::Runs`] first, the cheaper chain, and lays
/// [`ChartLayout::Spans`] where a refusal the layout can change answers
/// on runs ([`chart_ladder`]): a run's axis-aligned window over a sloped
/// run reaches farther sideways than its spans' windows do, so it can
/// cross a sign change of the transverse gradient where no span's window
/// does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartLayout {
    /// One window per run of consecutive spans whose hull stays within
    /// its graded pad ([`RUN_EXTENT_PADS`]).
    Runs,
    /// One window per span.
    Spans,
}

/// The region limb 3 proved one-arc-ness over, by the kind of tube
/// that proved it.
///
/// **Ladder structure** (C6's `f64` selection lane). No trilean reads it,
/// but it is
/// what the exhaustiveness accounting banks: a cell inside the recorded
/// region is accounted, so the region recorded must be the one proved.
#[derive(Clone, Copy, Debug)]
pub enum SsiTube {
    /// The ℝ³ arm: limb 3's cover of the carrier at a rung
    /// ([`noded_chain`]), each box padded by the rung, or less beside a
    /// node, and a node end's box its cube, is the proved region.
    ///
    /// On a search's branch those boxes lie along the world's axes. On an edge
    /// certified at rest they may lie along the pair's own ([`SeatedPair`]),
    /// where the world's did not prove it, and nothing here says which: such a
    /// tube is a record of how the edge was proved, not a region to rebuild.
    Spatial {
        /// The tube's rung, in metres: the widest of the ladder whose
        /// cover of the carrier, each box padded by it (or less beside a
        /// node), is proved one arc. The exhaustiveness accounting reads it, and its box
        /// count is [`SsiCertificate::tube_boxes`].
        radius: f64,
        /// A second rung proved over its own cover, where a carry asked
        /// one of the branch ([`narrow_rung`]); `None` where none was
        /// asked: on an edge certified at rest and on a search's branch
        /// nobody carries.
        narrow: Option<NarrowRung>,
        /// At each end of the carrier, start first, that is a node (C2's
        /// node end, at a cone's apex or a crossing tangency): the
        /// half-width of the cube about
        /// the carrier's end that the node's own reading holds, the
        /// chain's last box ([`cube_ends`]); `None` at any other end.
        nodes: CubeHalves,
    },
    /// The chart arm (plane × NURBS): a chain of windows over runs of
    /// the wall pcurve's spans, or one per span where `layout` is
    /// [`ChartLayout::Spans`] ([`chart_tube`]), padded per axis
    /// in chart units. The rung is the ladder radius in metres that was
    /// tried, a label and not a metre bound on the region; the pads are
    /// that radius divided by each axis's chart speed, and they are the
    /// proved region.
    Chart {
        /// The ladder rung tried, in metres.
        rung: f64,
        /// The pad along `u`, in chart units.
        pad_u: f64,
        /// The pad along `v`, in chart units.
        pad_v: f64,
        /// At each end of the pcurve, start first, that is a node (C2's
        /// node end): the half-widths along `u` and `v` of the box about
        /// the end that the node's own reading holds, the chain's last
        /// box ([`chart_tube`]); `None` at any other end.
        nodes: [Option<(f64, f64)>; 2],
        /// How the chain is laid over the pcurve's spans: the layout
        /// that proved it, which every reader rebuilds ([`chart_tube`]).
        layout: ChartLayout,
    },
    /// The two-chart arm (NURBS × NURBS): a per-span chain of ℝ⁴ boxes,
    /// each the product of the two pcurves' span windows, padded per
    /// axis in each chart's units. As on the chart arm, the rung is the
    /// ladder radius tried and the pads are the proved region.
    TwoChart {
        /// The ladder rung tried, in metres.
        rung: f64,
        /// The first chart's pads along `u` and `v`, in its units.
        pad_a: (f64, f64),
        /// The second chart's pads along `u` and `v`, in its units.
        pad_b: (f64, f64),
    },
    /// The wall's whole chart, for a line of it that is known before any search
    /// (`ssi::known_line`): a row in a plane that the wall climbs
    /// through at every point, or a column on a cylinder that the wall's
    /// section passes through once there. Across the line the wall meets the
    /// partner once at most, so its arc is the only one there is.
    WholeChart,
}

impl SsiTube {
    /// The one radius, metres, that the tube holds about every point of its
    /// carrier; `None` beside a node, where it is narrower, and for a tube
    /// in a chart, whose pads are no metres.
    #[must_use]
    pub fn radius(&self) -> Option<f64> {
        match *self {
            Self::Spatial {
                radius,
                nodes: [None, None],
                ..
            } => Some(radius),
            Self::Spatial { .. }
            | Self::Chart { .. }
            | Self::TwoChart { .. }
            | Self::WholeChart => None,
        }
    }
}

/// **The narrowest rung of the ladder whose own cover of a carrier,
/// each box padded by it (or less beside a node), is proved one arc**
/// (C2): a second claim
/// about the carrier beside its tube, which a marched component's pad
/// and a loop's winding are read off. It is the tube's rung and count
/// where no narrower rung proves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NarrowRung {
    /// The rung, in metres.
    pub rung: f64,
    /// How many boxes its chain has, which the reader of the chain that its
    /// proof hands on checks.
    pub boxes: u32,
}

impl geom_core::solved::net_certificate_roster::Listed for SsiCertificate {}

/// **What limb 1 measured**: the schedule it sampled a carrier at, and the
/// largest residual there (it steers, it does not certify).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnLocus {
    /// How many samples ([`CERT_SAMPLES`]).
    pub samples: u32,
    /// The largest on-locus residual over them, in metres. Against an
    /// analytic operand it is the measured miss's floor, a lower bound on the
    /// distance (zero where every sample's form value encloses zero).
    pub max: f64,
}

impl OnLocus {
    /// `max` over the certificate's schedule.
    pub(crate) fn scheduled(max: f64) -> Self {
        Self {
            samples: CERT_SAMPLES,
            max,
        }
    }

    /// The worse of the two, over one schedule.
    pub(crate) fn worst(self, other: Self) -> Self {
        Self {
            max: crate::carrier_net::widest(self.max, other.max),
            ..self
        }
    }
}

/// The three-limb certificate of a rung-3 fitted carrier. Every field
/// is a bound the corresponding limb proved, in the unit its own doc
/// names: metres, except the chart tube's pads ([`SsiTube::Chart`]).
///
/// Every field is an `f64` whatever scalar the limbs ran at: each is a
/// bound, a rung or a count that the run decided against, and none is an
/// operand of the scalar's arithmetic (`geom-core` README, DL5.2).
#[derive(Clone, Copy, Debug)]
pub struct SsiCertificate {
    /// Limb 1: what it sampled, over the analytic operands. A chart is not
    /// sampled, since limb 2's bound on it holds at every sample: so `None`
    /// between two charts, where limb 1 measured nothing, and for a known
    /// line, whose own numbers bound it in limb 2 ([`SsiTube::WholeChart`]).
    pub on_locus: Option<OnLocus>,
    /// Limb 2: the certified **sup-norm** bound over the whole span, in
    /// meters. This is the number that certifies: the certification's own
    /// upper bound, the operands' widths paid inside interval arithmetic.
    pub hull_sup: f64,
    /// Limb 3: the region the tube proved, by kind ([`SsiTube`]).
    pub tube: SsiTube,
    /// Limb 3: the smallest certified transversality margin over the
    /// box chain, in meters — the headroom of the one-arc proof. The
    /// ring's zero-free lower bound times the lower end of the caller's
    /// feature extent, rounded down.
    pub tube_transversality: f64,
    /// Limb 3: how many boxes the tube's chain has (on the ℝ³ arm the
    /// cover at [`SsiTube::Spatial`]'s `radius`, not its narrow rung's,
    /// which carries its own count). A reader that re-derives the chain
    /// takes it only at this count ([`counted_chain`]).
    pub tube_boxes: u32,
}

/// Which limb a certificate refusal came from — so a consumer (and the
/// acceptance suite) can tell them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SsiLimb {
    /// Limb 1 — on-locus residual.
    OnLocus,
    /// Limb 2 against an analytic operand — the carrier's certified
    /// distance bound from the surface, the carrier read alone.
    HullSup,
    /// Limb 2 against a NURBS operand — the certified bound on
    /// `|S(P(t)) − C(t)|`, the carrier read through its pcurve: a bound
    /// on the carrier's miss and on the pcurve's together.
    HullSupChart,
    /// Limb 2 against an analytic operand — the reader's certified lower
    /// bound in metres on the carrier's distance from the surface at one
    /// of its breaks, past the band's zero, measured where the bound did
    /// not clear.
    HullValue,
    /// Limb 2 against a NURBS operand — `|S(P(t)) − C(t)|` at one of the
    /// composite's breaks, past the band's zero: the carrier against the
    /// surface point its pcurve names, which bounds its miss from the
    /// surface from above, so the bound over a span holding the break
    /// cannot clear.
    HullValueChart,
    /// [`HullValueChart`](Self::HullValueChart) at a break where the
    /// carrier's own distance from the surface, read through its foot
    /// as limb 1 reads it, decides Zero: the carrier is on the surface
    /// there, so the value past the band is the pcurve's own miss of
    /// the carrier's foot path.
    ImageMiss,
    /// Limb 3 — the uniqueness tube.
    Tube,
}

impl SsiLimb {
    /// The limb's display name.
    pub fn name(self) -> &'static str {
        match self {
            Self::OnLocus => "limb 1 (on-locus residual)",
            Self::HullSup => "limb 2 (control-hull sup-norm bound)",
            Self::HullSupChart => "limb 2 (control-hull sup-norm bound through its pcurve)",
            Self::HullValue => "limb 2 (the carrier's residual at a break of its composite)",
            Self::HullValueChart => {
                "limb 2 (the carrier against its pcurve's surface point at a break of its \
                 composite)"
            }
            Self::ImageMiss => {
                "limb 2 (the pcurve's surface point against a carrier on the surface, at a \
                 break of its composite)"
            }
            Self::Tube => "limb 3 (uniqueness tube)",
        }
    }

    /// **The question this limb decides** of a fitted carrier
    /// ([`Self::question_of`]).
    #[must_use]
    pub fn question(self) -> String {
        self.question_of("the fitted carrier", "its surfaces")
    }

    /// **The question this limb decides**, as a refusal that could not
    /// decide it states it after "whether": the quantity measured and what
    /// passes, where [`Self::name`] names the stage. `carrier` is measured
    /// from `surfaces`, in the words of the lane that asks.
    pub(crate) fn question_of(self, carrier: &str, surfaces: &str) -> String {
        match self {
            Self::OnLocus => format!("{carrier}'s on-locus residual is within the tolerance"),
            Self::HullSup => {
                format!("the bound on {carrier}'s distance from {surfaces} is within the tolerance")
            }
            Self::HullSupChart => format!(
                "the bound on {carrier}'s distance from its surface, read through its pcurve, is \
                 within the tolerance"
            ),
            Self::HullValue => format!(
                "{carrier}'s distance from {surfaces} at a point of it is within the tolerance"
            ),
            Self::HullValueChart | Self::ImageMiss => format!(
                "{carrier}'s distance from the surface point its pcurve names is within the \
                 tolerance"
            ),
            Self::Tube => format!("{} is clear of zero", crate::certify::TUBE_CROSSING_BOUND),
        }
    }

    /// The certification check a refusal of this limb is a refused arm
    /// of where the limb judges a carrier against its surfaces, with
    /// its image a witness: the SSI door, and the edge certifier's
    /// lanes that run the limbs (their ending is
    /// [`crate::CertCheck`]'s [`crate::recourse::DoorCheck::recourse`]).
    /// What a limb's value measures is
    /// the door's to say: where the image under judgement is a STORED
    /// one, the value at a break is that image's own miss
    /// (`PcurveCheck::of_fitted_limb`). Limbs 1 and 2 are the fitted
    /// carrier's on-locus residual and sup-norm bound; limb 2's value at
    /// a break is a lower bound on the carrier's distance there against
    /// an analytic operand, and against a NURBS operand the sup-norm bound's quantity at a point,
    /// a bound on the miss like it; limb 3's margin is a lower bound on
    /// the operands' transversality over the box chain.
    #[must_use]
    pub fn check(self) -> CertCheck {
        match self {
            Self::OnLocus => CertCheck::PlaneNurbsOnLocus,
            Self::HullSup | Self::HullSupChart => CertCheck::PlaneNurbsHull,
            Self::HullValue => CertCheck::AnalyticBreakResidual,
            Self::HullValueChart | Self::ImageMiss => CertCheck::PlaneNurbsHullValue,
            Self::Tube => CertCheck::TransversalityTube,
        }
    }
}

/// **The certificate's grid over a domain**: its [`SSI_CERT_SPANS`] equal
/// spans' breaks, less each one on or near an interior knot of a curve in
/// `clear_of` ([`geom_core::spline::algebra::GRID_CLEARANCE`] of the
/// spacing), where it would raise the knot's multiplicity or open a
/// narrow span beside it. Each caller names the curves its reading merges
/// the grid with, and whether it needs one at all.
fn spans_grid((lo, hi): (f64, f64), clear_of: &[&KnotVector]) -> Vec<f64> {
    let knots: Vec<f64> = clear_of
        .iter()
        .flat_map(|kv| kv.interior_knots())
        .map(|(k, _)| k)
        .collect();
    range_grid_points(lo, hi, SSI_CERT_SPANS, &knots)
}

/// The breaks limb 3's box chain cuts a spline carrier at so it has
/// small spans to work with: the domain's grid ([`spans_grid`]). It
/// reads the DESCRIBED carrier with these breaks taken in the
/// certification ring ([`refined_net`]), never a refined curve with
/// `f64` weights.
fn cert_grid(kv: &KnotVector) -> Vec<f64> {
    // Already fine enough: a carrier that the marcher's step rule
    // already gave hundreds of spans gains nothing from more breaks.
    if kv.control_count() >= SSI_CERT_SPANS + kv.degree() {
        return Vec::new();
    }
    spans_grid(kv.domain(), &[kv])
}

/// What [`refined_net`] reads of a carrier: the refined vector, the
/// Cartesian net, and the homogeneous channels and weights it was read
/// from.
type RefinedNet = (
    KnotVector,
    [Vec<Interval>; 3],
    [Vec<Interval>; 3],
    Vec<Interval>,
);

/// A carrier's control net refined at [`cert_grid`]: its homogeneous
/// channels `(w·P, w)` through [`RingRefinement::refine`], kept, and
/// de-homogenized ([`dehomogenize`]), so every point encloses the
/// refined net of the described carrier. Beside the refined vector;
/// `None` when the insertion chain refuses, `coords` is not three
/// channels, or a refined weight is not certainly positive. A channel
/// that is not one entry per weight comes back refused entry by entry
/// ([`RingRefinement::refine`]'s extent guard), which every hull read
/// off it refuses.
fn refined_net(kv: &KnotVector, w: &[Interval], coords: &[Vec<Interval>]) -> Option<RefinedNet> {
    let refinement = RingRefinement::new(kv, &cert_grid(kv)).ok()?;
    let [cx, cy, cz] = coords else {
        return None;
    };
    let rw = refinement.refine(w);
    let homogeneous = [cx, cy, cz].map(|c| {
        let homogeneous: Vec<Interval> = c.iter().zip(w).map(|(x, w)| *x * *w).collect();
        refinement.refine(&homogeneous)
    });
    let [x, y, z] = &homogeneous;
    let coords = [
        dehomogenize(x, &rw)?,
        dehomogenize(y, &rw)?,
        dehomogenize(z, &rw)?,
    ];
    Some((refinement.knots().clone(), coords, homogeneous, rw))
}

/// The widest a frame direction's component may enclose and still be
/// read as one direction: a frame re-minted at an enclosure scalar from
/// an `f64` one (`Frame`'s walk) is an enclosure of one
/// rotation about an ulp wide at each entry, and nothing a computation
/// widened is this narrow. It is `16·EPSILON`, 32 units in the last
/// place of an entry below one.
// bare-rounding: pose — a pose read at rounding's zero, owed a decision at the band.
const FRAME_ROUNDING: f64 = 16.0 * f64::EPSILON;

/// **A frame direction as `f64` structure**: each component's midpoint,
/// and the turn the enclosure allows, an upper bound on the angle
/// between any unit direction it encloses and the midpoint; `None` when
/// a component is wider than [`FRAME_ROUNDING`] or not a number. An
/// exact direction allows no turn.
///
/// A unit `a` within `δ` of the midpoint `m` (`|a − m| ≤ δ`, `δ` the
/// box's diagonal) stands at an angle `θ` from `m`'s direction with
/// `sin θ ≤ δ/|m|`, and `|m| ≥ 1 − δ`; the bound charges `θ` as
/// `1.01·δ/(1 − δ)`, which covers `asin` at these widths.
///
/// The chart tube's partner ([`chart_partner_form`]) reads a frame's
/// direction at `f64` here, through the components' certified brackets.
fn frame_direction(d: [(f64, f64); 3]) -> Option<([f64; 3], f64)> {
    let mut mid = [0.0; 3];
    let mut diag = 0.0_f64;
    for (k, (lo, hi)) in d.into_iter().enumerate() {
        let width = hi - lo;
        if lo.is_nan() || hi.is_nan() || width.is_nan() || width > FRAME_ROUNDING {
            return None;
        }
        mid[k] = lo + width / 2.0;
        diag += width.powi(2);
    }
    let delta = diag.sqrt();
    let turn = if delta == 0.0 {
        0.0
    } else {
        1.01 * delta / (1.0 - delta)
    };
    Some((mid, turn))
}

/// Limb 1 + limb 2 against one **analytic** operand. Limb 2 is the edge
/// certificate's own reader ([`crate::pcurve_cache::limb2_offset_sup`] against the carrier:
/// the operand's canonical form with enclosure-valued coefficients,
/// composed along the carrier's net in the operand's frame, converted to
/// metres per part), read against the operand's whole carrier, since a
/// pair's section is a section of carriers (C5): on a cone, the double
/// cone.
///
/// Limb 1 is the within-band reader's measured miss
/// ([`crate::within_band::MissMeter`]) at the schedule: each station's
/// distance from the operand, read from below, so a station decided past
/// the band is a miss of the carrier and one within it proves nothing
/// limb 2 does not.
// bounds: rung3 — M6-2, the SSI rung-3 certificate
pub(crate) fn analytic_limbs<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    surface: &Surface<T>,
    band: Band,
    at: &mut Refused,
) -> Result<(f64, f64), SsiError> {
    use crate::pcurve_cache::projected::Offset;
    let span = crate::carrier_net::carrier_span(carrier, params);
    let (t0, t1) = span.domain;
    // The reader runs once, when limb 1 refuses (to locate its uncleared
    // parts) or for limb 2: limb 1's samples are the cheaper check and go
    // first.
    let reader = || {
        crate::pcurve_cache::limb2_offset_sup(
            carrier,
            params,
            surface,
            crate::pcurve_cache::Limb2Locus::Carrier,
            band,
        )
    };
    let mut read = None;
    // ---- limb 1: the fixed schedule ----
    // The schedule on the carrier's held span (its own ends, its
    // interior stations chosen points); the value channel names a
    // refused sample. Limb 1 is owed by every carrier (C2), so an operand
    // the meter cannot read refuses it by name rather than passing
    // unread. A station's floor is never `None` on geometry: a point is a
    // degree-0 piece, whose rows' products are never empty, and no form but the torus
    // reads a pose, which is a choice of expansion and not a branch. A
    // point where the form degenerates (a cone's apex, an uncertified
    // lift) reads a floor of zero, no miss, and limb 2 decides there. So
    // a station that does not read is a defect of the meter, refused by
    // name.
    let unread = || SsiError::UnsupportedCertificate {
        what: "limb 1's measured miss reads no distance against this operand (a spindle \
               sheet, a spline stand-in, or a chart frame or form row that does not certify)",
    };
    let meter = crate::within_band::MissMeter::of(surface).ok_or_else(unread)?;
    let mut worst = 0.0_f64;
    for i in 0..CERT_SAMPLES {
        let t = sample_param(t0, t1, i);
        let station = span.station(i, CERT_SAMPLES).on(carrier);
        let floor = meter.floor(station).ok_or_else(unread)?;
        worst = worst.max(floor);
        let missed = floor_read(crate::within_band::MissMeter::<T>::decide(
            SectionLimbRead::OnLocus,
            floor,
            band,
        ));
        if miss_locatable(&missed) {
            at.spans.push(RefusedSpan { lo: t, hi: t });
            if let Ok(read) = read.get_or_insert_with(reader) {
                at.spans.extend(read.uncleared.iter().copied());
            }
        }
        miss_verdict(SsiLimb::OnLocus, missed, floor, at)?;
    }
    // ---- limb 2: the reader's distance bound ----
    // A measured miss at a break is decided first, at the value's
    // predicate, then the bound over the carrier at the bound's; a
    // refusal locates the reading's uncleared parts.
    let read = read.unwrap_or_else(reader).map_err(offset_refusal)?;
    let arm = &ANALYTIC_HULL;
    let upper = read.upper();
    let sup = match read.offset {
        Offset::Bound(sup, _) => sup,
        Offset::Miss { floor, bound } => {
            let missed = decide_apart(arm.value, DistanceFloor::<T, _>::bound(floor), band);
            at.spans.extend(read.uncleared.iter().copied());
            miss_verdict(arm.value_limb, floor_read(missed), floor, at)?;
            bound.map_err(offset_refusal)?
        }
    };
    let decided = decide_reported(arm.sup, Margin::<T>::at_most(sup), band);
    if locatable(&decided) {
        at.spans.extend(read.uncleared.iter().copied());
    }
    bound_verdict(arm.sup_limb, decided.map_err(Escalation::erased), upper, at)?;
    Ok((worst, sup))
}

/// The search's refusal for a reader's: an escalation names limb 2's
/// bound, a carrier with no net keeps its refusal, and every other one is
/// a bound the composite could not certify.
///
/// None is located for refinement ([`Refused`]): the reader's own
/// refusals carry no residual a denser carrier drives down. An
/// escalation or a sector is a face's nappe undecided at the window's
/// middle, which no refit moves, and a search reads the whole carrier
/// ([`crate::pcurve_cache::Limb2Locus::Carrier`]) and asks for none; a
/// carrier with no net over a span is a closed form's (a fitted carrier
/// is its own net); and the rest are the composite refusing the
/// kernel's own data.
fn offset_refusal(e: crate::PcurveCertifyError) -> SsiError {
    use crate::PcurveCertifyError as E;
    match e {
        E::Escalated { cause, .. } => SsiError::CertificateEscalated {
            limb: SsiLimb::HullSup,
            cause,
        },
        E::CarrierEnclosure(refusal) => SsiError::CarrierEnclosure(refusal),
        E::SectorRefused { channel, .. } => SsiError::UnsupportedCertificate {
            what: channel.describe(),
        },
        E::UnsupportedChart { .. } => SsiError::UnsupportedCertificate {
            what: "no canonical form for this surface kind (a spline stand-in and its offset \
                   description have none)",
        },
        _ => SsiError::UnsupportedCertificate {
            what: "the operand's canonical implicit form composed along the carrier has no \
                   certified bound",
        },
    }
}
/// Whether an image on `knots` stops short of `span`, or a NaN end leaves
/// that unknown: a bound over the image's domain then says nothing at the
/// span's ends.
pub(crate) fn stops_short(knots: &KnotVector, (lo, hi): (f64, f64)) -> bool {
    let (d0, d1) = knots.domain();
    !(d0 <= lo && hi <= d1)
}

/// What an image refuses with where it [`stops_short`].
pub(crate) const IMAGE_STOPS_SHORT: &str = "the image's domain stops short of the edge's interval, \
     so its hull bound says nothing about the edge's ends";

/// **A carrier's image on a spline chart, read for the certificate of the
/// chart's pcurve row** (C4's check 4): the one reading of
/// `sup |S(P(t)) − C(t)|` that the row's door and an edge's limbs 1 and 2
/// on that chart both rest on (C2).
///
/// **The image covers the span it is read for**, checked where this is made
/// ([`stops_short`]). The bound is over the image's domain, so it holds at
/// every parameter of the span, a limb 1's stations among them, and a caller
/// that reads the bound for the span asks nothing more.
pub(crate) struct ImageOnChart<'a, T: Real> {
    carrier: &'a Curve3<T>,
    image: &'a NurbsCurve2<T>,
    chart: &'a NurbsSurface<T>,
    image_coords: Vec<Vec<Interval>>,
    image_weights: Vec<Interval>,
    chart_coords: Vec<Vec<Interval>>,
    chart_weights: Vec<Interval>,
    /// The breaks every round is cut at ([`chart_grid`]).
    grid: Vec<f64>,
    escape: ChartEscape,
}

// bounds: rung3 — M6-2, the SSI rung-3 certificate: limb 2 on a spline chart, which the fitted
// pcurve door's check 4 is too
impl<'a, T: Decide + Bounds + CertifiedEnclosure> ImageOnChart<'a, T> {
    /// `carrier` read on `chart`, which closes as `closure` says, through
    /// `image`, held to the chart's knot rectangle over `span`. It records
    /// which seam line the image stands at ([`NetClosure::stand`]).
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] where the image stops short of
    /// `span` ([`stops_short`]), and [`chart_escape`]'s.
    pub(crate) fn of(
        carrier: &'a Curve3<T>,
        image: &'a NurbsCurve2<T>,
        (chart, closure): (&'a NurbsSurface<T>, NetClosure),
        span: (f64, f64),
        band: Band,
    ) -> Result<Self, SsiError> {
        let knots = image.knots_f64_interim();
        if stops_short(knots, span) {
            return Err(SsiError::UnsupportedCertificate {
                what: IMAGE_STOPS_SHORT,
            });
        }
        let (image_coords, image_weights) = (image.certified_coords(), image.certified_weights());
        let held = (knots, &image_weights[..], &image_coords[..]);
        let escape = chart_escape::<T>(held, span, (chart, closure), band)?;
        closure.stand(chart, image, span);
        Ok(Self {
            grid: chart_grid(carrier, knots),
            escape,
            carrier,
            image,
            chart,
            image_coords,
            image_weights,
            chart_coords: chart.certified_coords(),
            chart_weights: chart.certified_weights(),
        })
    }

    /// One round of the composite, cut at `cuts` besides the grid.
    fn round(&self, cuts: &[f64]) -> Result<Hull, SsiError> {
        let (image, chart) = (self.image, self.chart);
        carrier_chart_round(
            self.carrier,
            (
                image.knots_f64_interim(),
                &self.image_weights,
                &self.image_coords,
            ),
            (
                chart.knots_u_f64_interim(),
                chart.knots_v_f64_interim(),
                &self.chart_weights,
                &self.chart_coords,
            ),
            self.escape.closed,
            &self.grid,
            cuts,
        )
    }

    /// **`sup |S(P(t)) − C(t)|` over the image's domain, decided at `band`**:
    /// the rounds halved until one rule stops them ([`subdivide`]), the hold
    /// to the rectangle, and the bound ([`hull_limb`]). `on_chart` says
    /// whether the carrier itself is on the chart at a break the bound is
    /// refused at, where the caller tells the image's miss from the
    /// carrier's ([`SsiLimb::ImageMiss`]).
    ///
    /// # Errors
    ///
    /// The composite's, or either limb's refusal, located in `at`.
    pub(crate) fn sup(
        &self,
        on_chart: impl FnOnce(f64) -> bool,
        band: Band,
        at: &mut Refused,
    ) -> Result<f64, SsiError> {
        // Every coefficient of every operand enters interval arithmetic
        // through its own bracket (`certified_coords`), so a widened control
        // net widens the composite and the bound stays honest.
        let stopped = subdivide(|cuts: &[f64]| self.round(cuts), band)?;
        let arm = match stopped {
            Subdivided::Value { at: tb, .. } if on_chart(tb) => &CHART_IMAGE_HULL,
            _ => &CHART_HULL,
        };
        let reach = chart_domain_limb::<T>(&self.escape, arm, band, at)?;
        hull_limb::<T>(arm, stopped, reach, band, at)
    }

    /// The carrier's distance from the chart at `station`, by a projection
    /// started at the image's point there: a *check*, so that a disagreement
    /// is visible and not hidden by a search that lands somewhere else.
    fn foot(&self, station: SpanParam<T>) -> geom::SurfaceProjectionRun<T> {
        let [u, v] = self.escape.seed(
            station
                .on_image(self.image)
                .map(|x| x.middle().unwrap_or(f64::NAN)),
        );
        self.chart.project_from_seed(station.on(self.carrier), u, v)
    }
}

/// **Limbs 1 and 2 on a spline chart: the certificate of the chart's pcurve
/// row** (C2), over the carrier's whole span. The number is the row's
/// envelope, a bound on `|S(P(t)) − C(t)|` at every parameter, so it holds at
/// limb 1's samples too and nothing is asked there of a carrier that it
/// clears.
///
/// **Where it does not clear, limb 1 names the refusal** if a station of its
/// schedule reads the carrier off the chart ([`off_the_chart`]): the bound is
/// on the carrier's miss and the image's together, and only the carrier's own
/// distance from the chart, measured, tells one from the other. The name is
/// all that it gives: what the refusal left refinement in `at` is limb 2's.
///
/// **The log carries the decision that the refusal names**: where limb 1
/// names it, that station's distance, and nothing of limb 2's, which the name
/// replaces; otherwise limb 2's whole record.
// bounds: rung3 — M6-2, the SSI rung-3 certificate
pub(crate) fn chart_limbs<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    pcurve: &NurbsCurve2<T>,
    (surface, closure): (&NurbsSurface<T>, NetClosure),
    band: Band,
    at: &mut Refused,
) -> Result<f64, SsiError> {
    let span = crate::carrier_net::carrier_span(carrier, params);
    let read = ImageOnChart::of(carrier, pcurve, (surface, closure), span.domain, band)?;
    let mut off = None;
    let sup = geom_core::k_stats::step(
        "limb 1 reads the carrier itself off the chart, and that distance, decided below, is what the refusal names",
        || read.sup(|tb| carrier_on_chart(&read, &span, tb, band), band, at),
        |sup| {
            if let Err(SsiError::CertificateLimb { .. } | SsiError::CertificateEscalated { .. }) =
                sup
            {
                off = off_the_chart(&read, &span, band);
            }
            off.is_some()
        },
    );
    let Some(distance) = off else {
        return sup;
    };
    let decided = decide_reported(SectionLimbRead::OnLocusFoot, Margin::of(distance), band);
    limb_verdict(
        SsiLimb::OnLocus,
        decided.map_err(Escalation::erased),
        || RefusedResidual::Over(distance.ends().map_or(f64::NAN, Ends::hi)),
        &mut Refused::default(),
    )
    .and(sup)
}

/// What `read` finds of a refusal that limb 2 has already made, off the log:
/// it only names that refusal (ledger row F21).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, refusal (ledger row F21): limb 1's feet and the image-miss tell only name the refusal limb 2 has already made"
)]
fn naming<R>(read: impl FnOnce() -> R) -> R {
    geom_core::k_stats::unlogged("F21", read)
}

/// Whether the carrier's own foot at the break `tb` decides it on the chart:
/// the miss past the band there is then the image's ([`SsiLimb::ImageMiss`]).
/// It reads the run's best iterate, whatever stopped it: its distance can
/// show the carrier on the surface and nothing else.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a refusal's name
fn carrier_on_chart<T: Decide + Bounds + CertifiedEnclosure>(
    read: &ImageOnChart<'_, T>,
    span: &crate::carrier_net::CarrierSpan<T>,
    tb: f64,
    band: Band,
) -> bool {
    let station = if tb == span.domain.0 {
        span.ends[0]
    } else if tb == span.domain.1 {
        span.ends[1]
    } else {
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
        //   place: the image-miss tell's break: an interior point limb 2's subdivision chose,
        //   where the carrier's foot is read (the ends are the span's own)
        SpanParam::InT(T::from_f64(tb))
    };
    read.foot(station).best.is_some_and(|foot| {
        naming(|| {
            crate::stopped_foot::stopped_within(SectionLimbRead::ImageMissTell, foot.distance, band)
        })
    })
}

/// **Limb 1 on a spline chart: how far the carrier itself stands off the
/// chart**, at the first station of the schedule that shows a miss, or else
/// at the first whose distance is in the band; `None` where every station is
/// on the chart or reads no foot. Limb 2 has refused already, so this only
/// finds what names the refusal, and is read off the log (ledger row F21).
///
/// A station stands off where its foot from the image's point does and the
/// nearest foot of the whole chart does too
/// ([`crate::stopped_foot::nearest_foot`]): a far foot beside a nearer one is
/// the image's.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a refusal's name
fn off_the_chart<T: Decide + Bounds + CertifiedEnclosure>(
    read: &ImageOnChart<'_, T>,
    span: &crate::carrier_net::CarrierSpan<T>,
    band: Band,
) -> Option<T> {
    use crate::stopped_foot::{Off, nearest_foot, stopped_off};
    let name = SectionLimbRead::OnLocusFoot;
    let nearest = |i| {
        let station = span.station(i, CERT_SAMPLES);
        stopped_off(name, read.foot(station).best?.distance, band)?;
        let run = read.chart.project(station.on(read.carrier));
        let foot = nearest_foot(run, band, name).ok()?;
        let distance = foot.iterate().distance;
        Some((distance, stopped_off(name, distance, band)?))
    };
    naming(|| {
        let mut in_band = None;
        for (distance, off) in (0..CERT_SAMPLES).filter_map(nearest) {
            match off {
                Off::Past => return Some(distance),
                Off::InBand => in_band = in_band.or(Some(distance)),
            }
        }
        in_band
    })
}

/// The breaks a chart round cuts `carrier` at besides its own `cuts`,
/// against a pcurve on `image`: a spline's [`chart_breaks`]; any other
/// carrier the image's interior knots and the image domain's grid clear
/// of them ([`spans_grid`]).
pub(crate) fn chart_grid<T: Real>(carrier: &Curve3<T>, image: &KnotVector) -> Vec<f64> {
    if let Curve3::Nurbs(net) = carrier {
        return chart_breaks(net.knots_f64_interim(), image);
    }
    let mut grid = spans_grid(image.domain(), &[image]);
    grid.extend(image.interior_knots().map(|(k, _)| k));
    grid
}

/// One round of limb 2 against a spline chart for any carrier: its net
/// from the carrier-enclosure door ([`crate::carrier_net::carrier_net`])
/// over the pcurve's domain, cut at `grid` and `cuts`, composed with the
/// pcurve into the chart ([`chart_round`]), read in the cover of its
/// `closed` channels ([`ChartEscape::closed`]). The one round of the SSI
/// door's NURBS operand and of the fitted row's chart.
pub(crate) fn carrier_chart_round<T: geom_core::CertifiedBounds>(
    carrier: &Curve3<T>,
    pimage: CurveOperand<'_>,
    schart: ChartOperand<'_>,
    closed: [bool; 2],
    grid: &[f64],
    cuts: &[f64],
) -> Result<Hull, SsiError> {
    let breaks: Vec<f64> = grid.iter().chain(cuts).copied().collect();
    let net = crate::carrier_net::carrier_net(carrier, pimage.0.domain(), &breaks)
        .map_err(SsiError::CarrierEnclosure)?;
    chart_round(net.operand(), pimage, schart, closed, net.cuts())
}

/// A curve operand of limb 2's composite as certification data: its
/// knots, weights and certified control coordinates.
pub(crate) type CurveOperand<'a> = (&'a KnotVector, &'a [Interval], &'a [Vec<Interval>]);

/// A spline chart operand of limb 2's composite as certification data:
/// its two knot vectors, weights and certified control coordinates.
pub(crate) type ChartOperand<'a> = (
    &'a KnotVector,
    &'a KnotVector,
    &'a [Interval],
    &'a [Vec<Interval>],
);

/// One round of limb 2 against a spline chart: the carrier and its
/// pcurve composed into `chart`, read in the cover of its `closed`
/// channels ([`tensor::SurfaceCertData::closed_in`]) and cut at `breaks`
/// besides both curves' knots ([`chart_composite`]). The one home of the round for every
/// caller — the SSI door's NURBS operand and the fitted row's chart —
/// each refusal named for its operand.
pub(crate) fn chart_round(
    (ck, cw, cc): CurveOperand<'_>,
    (pk, pw, pc): CurveOperand<'_>,
    (su, sv, sw, sc): ChartOperand<'_>,
    closed: [bool; 2],
    breaks: &[f64],
) -> Result<Hull, SsiError> {
    let malformed = |what| move |_| SsiError::UnsupportedCertificate { what };
    let cdata = CurveCertData::enclosed(ck, cw, cc).map_err(malformed(
        "the fitted carrier's enclosure data is malformed",
    ))?;
    let pdata = CurveCertData::enclosed(pk, pw, pc)
        .map_err(malformed("the traced pcurve's enclosure data is malformed"))?;
    let sdata = tensor::SurfaceCertData::enclosed(su, sv, sw, sc)
        .map_err(malformed("the NURBS operand's enclosure data is malformed"))?
        .closed_in(closed);
    chart_composite(&cdata, &pdata, &sdata, breaks)
}

/// Limb 2's composite of one round: `S(P(t)) − C(t)` against the
/// spline chart `sdata`, enclosed as one tensor composite cut at
/// `extra` besides both curves' knots.
///
/// The tensor-product Bernstein composition encloses the difference at
/// the coefficient level, so the cancellation that IS the content of
/// `S(P(t)) = C(t)` survives into the bound (a first-order enclosure
/// adds the two variation radii and scales with the span width, ~1e-2 m
/// where the truth is ~1e-10 m). Data in, bounds out: nothing here
/// samples anything (C2.2). Both curves are decomposed onto the merged
/// break list by exact knot insertion, so a carrier and a pcurve on
/// different knot vectors are aligned structurally.
fn chart_composite(
    cdata: &CurveCertData<'_>,
    pdata: &CurveCertData<'_>,
    sdata: &tensor::SurfaceCertData<'_>,
    extra: &[f64],
) -> Result<Hull, SsiError> {
    let residual = tensor::surface_curve_residual(sdata, pdata, cdata, extra).map_err(|_| {
        SsiError::UnsupportedCertificate {
            what: "the tensor composite refused the carrier/pcurve pair (mismatched channel \
                   counts or knot domains — the shared-parameter identity is the entry \
                   requirement)",
        }
    })?;
    Ok(Hull {
        sup: residual.sup_bound(),
        breaks: residual.breaks().to_vec(),
        spans: residual.span_bounds().to_vec(),
        floors: residual
            .break_values()
            .iter()
            .map(|&v| zero_free_lower_bound(v))
            .collect(),
        work: residual.span_bounds().len(),
        data: (),
    })
}

/// A limb's verdict on its residual: `Ok` where it is zero to tolerance
/// (the `WedgeRead::Wedge` convention), and otherwise the limb's refusal,
/// recorded in `at` as one [`LimbRefusal`] — `definite`, read off the
/// residual's enclosure, as its residual on a definite refusal. A
/// margin that is no number records nothing: no density of samples
/// answers it.
fn limb_verdict(
    limb: SsiLimb,
    decided: Result<impl Into<SettledSign>, Indeterminate>,
    definite: impl FnOnce() -> RefusedResidual,
    at: &mut Refused,
) -> Result<(), SsiError> {
    match decided.map(Into::into) {
        Ok(SettledSign {
            sign: Sign::Zero, ..
        }) => Ok(()),
        Ok(SettledSign { margin, .. }) => {
            at.refusal = Some(LimbRefusal {
                limb,
                margin,
                residual: definite(),
                rectangle: false,
            });
            Err(SsiError::CertificateLimb { limb, margin })
        }
        Err(cause) => {
            if !cause.margin.is_invalid() {
                at.refusal = Some(LimbRefusal {
                    limb,
                    margin: cause.margin,
                    residual: RefusedResidual::InBand,
                    rectangle: false,
                });
            }
            Err(SsiError::CertificateEscalated { limb, cause })
        }
    }
}

/// What a floor under a limb's residual says of it: the margin of a shown miss,
/// `None` where it shows none, and the escalation of one that shows none and
/// lies past ε, which no upper bound can answer
/// ([`geom_core::k_stats::ShortFloor::escalate_past_zero`]).
fn floor_read<D: Decision>(
    decided: Result<Apart, Escalation<D>>,
) -> Result<Option<MarginDiag>, Indeterminate> {
    match decided.map_err(Escalation::erased)? {
        Apart::Shown(margin) => Ok(Some(margin)),
        Apart::NotShown(short) => short.escalate_past_zero().map_or(Ok(None), Err),
    }
}

/// A limb's verdict on a floor under its residual ([`floor_read`]): the refusal
/// that a shown miss is ([`RefusedResidual::Floor`]), and none where the floor
/// shows none.
fn miss_verdict(
    limb: SsiLimb,
    read: Result<Option<MarginDiag>, Indeterminate>,
    floor: f64,
    at: &mut Refused,
) -> Result<(), SsiError> {
    let decided = match read {
        Ok(None) => return Ok(()),
        Ok(Some(margin)) => Ok(SettledSign {
            sign: Sign::Positive,
            margin,
        }),
        Err(cause) => Err(cause),
    };
    limb_verdict(limb, decided, || RefusedResidual::Floor(floor), at)
}

/// A limb's verdict on an upper bound on its residual
/// ([`Margin::at_most`]), which shows no miss: `Ok` where it is zero to
/// tolerance, and otherwise undecided. Past the band, what refinement
/// drives down is the bound ([`RefusedResidual::Over`]).
fn bound_verdict(
    limb: SsiLimb,
    decided: Result<Decided, Indeterminate>,
    bound: f64,
    at: &mut Refused,
) -> Result<(), SsiError> {
    let past = matches!(&decided, Err(cause) if cause.edge_reach().above);
    let verdict = limb_verdict(limb, decided, || RefusedResidual::Over(bound), at);
    if past && let Some(refusal) = at.refusal.as_mut() {
        refusal.residual = RefusedResidual::Over(bound);
    }
    verdict
}

/// Whether a floor's answer is a refusal refinement can locate, as
/// [`locatable`] says of a limb's residual.
fn miss_locatable(read: &Result<Option<MarginDiag>, Indeterminate>) -> bool {
    match read {
        Ok(miss) => miss.is_some(),
        Err(cause) => !cause.margin.is_invalid(),
    }
}

/// Whether a limb's verdict is a refusal refinement can locate: a
/// definite one, or one undecided on a margin that is a number. A
/// margin that is no number is no residual a denser carrier answers, so
/// that refusal stands at once.
fn locatable<D: Decision>(decided: &Result<Decided, Escalation<D>>) -> bool {
    match decided {
        Ok(Decided { sign, .. }) => *sign != Sign::Zero,
        Err(cause) => !cause.source().margin.is_invalid(),
    }
}

/// A limb's composite, span by span, as a round of [`subdivide`] reads
/// it: a certified upper bound in metres on the carrier's residual over
/// each span, span `j` covering `[breaks[j], breaks[j+1]]`, and a
/// certified lower bound in metres on its magnitude at each break.
/// `data` is what the limb decides on once the rounds stop.
pub(crate) struct Hull<P = ()> {
    /// The bound over the whole carrier, the composite's own.
    pub(crate) sup: f64,
    pub(crate) breaks: Vec<f64>,
    pub(crate) spans: Vec<f64>,
    /// The residual's magnitude at `breaks[j]` is at least `floors[j]`,
    /// in metres (`0` where nothing is certified).
    pub(crate) floors: Vec<f64>,
    /// How many spans the round's composite recomputed, which
    /// [`SSI_HULL_WORK`] counts: the spans above, or more where the
    /// composite runs past the carrier they cover.
    pub(crate) work: usize,
    pub(crate) data: P,
}

/// Whether a certified upper bound clears the band's zero: a selection
/// on the bound's own bracket (C6's f64 lane), never the limb's decision.
/// A refused (`NaN`) bound does not clear.
pub(crate) fn clears(bound: f64, band: Band) -> bool {
    matches!(
        bound.partial_cmp(&band.zero()),
        Some(core::cmp::Ordering::Less | core::cmp::Ordering::Equal)
    )
}

/// A span of limb 2's composite a round halves: its ends and its bound.
#[derive(Clone, Copy)]
struct Halved {
    lo: f64,
    hi: f64,
    bound: f64,
}

impl<P> Hull<P> {
    /// Pushes onto `at` every span whose bound does not clear the band's
    /// zero. A selection of where to look, never a decision: the refusal
    /// it locates is decided by the limb, and a refused (`NaN`) span is
    /// selected.
    pub(crate) fn uncleared(&self, band: Band, at: &mut Vec<RefusedSpan>) {
        for (w, bound) in self.breaks.windows(2).zip(&self.spans) {
            if !clears(*bound, band) {
                at.push(RefusedSpan { lo: w[0], hi: w[1] });
            }
        }
    }

    /// The spans a round may halve, worst bound first: every span whose
    /// bound does not clear the band's zero and has a midpoint strictly
    /// inside it. A refused (`NaN`) span is not among them: interval
    /// arithmetic refused its piece, and a piece of it is refused alike.
    fn to_halve(&self, band: Band) -> Vec<Halved> {
        let mut spans: Vec<Halved> = self
            .breaks
            .windows(2)
            .zip(&self.spans)
            .map(|(w, &bound)| Halved {
                lo: w[0],
                hi: w[1],
                bound,
            })
            .filter(|s| !s.bound.is_nan() && !clears(s.bound, band))
            .filter(|s| {
                let m = s.mid();
                s.lo < m && m < s.hi
            })
            .collect();
        spans.sort_by(|a, b| b.bound.total_cmp(&a.bound).then(a.lo.total_cmp(&b.lo)));
        spans
    }

    /// The break whose certified floor is largest, with that floor,
    /// where it lies past the band's zero: no bound over a span holding
    /// the break can clear.
    fn past(&self, band: Band) -> Option<(f64, f64)> {
        self.breaks
            .iter()
            .zip(&self.floors)
            .map(|(&t, &floor)| (t, floor))
            .filter(|&(_, floor)| !clears(floor, band))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
}

impl Halved {
    /// Where the span is cut.
    fn mid(self) -> f64 {
        geom::mid_param(self.lo, self.hi)
    }
}

/// How many spans limb 2's rounds may recompute in all before it
/// refuses on the bound: each round rebuilds the whole composite, so a
/// round costs its composite's span count, and this is the sum over the
/// rounds after the first hull. A Bernstein hull's excess over the
/// function falls as the square of the span, so each round cuts it
/// about fourfold where the residual is smooth. A **structure** choice
/// (C6's f64 lane), not a decision: what it buys is which refusals end
/// on the bound.
///
/// Measured under an unbounded budget over the ci profiles of
/// geom-brep, topo, step-import and sweep (820 limb-2 calls, 797 cleared
/// on the first hull, 15 refused on a break's value there): every call
/// that decided by subdividing spent at most 826 spans. The adversarial
/// wall of `m` C0 spans under each composite span (`ssi_limb3_one_arc`)
/// clears at 268 (414 at its steepest P/N) for m = 64, 1273 (2018) for
/// m = 256 and 5908 (11 374) for m = 1024 at the default ε, where the
/// pcurve's values at the breaks fall on the wall's knots but for a few,
/// and at 628 (1314), 2740 (5538) and 11 188 (22 434) at ε 1e-6, where
/// the foot points' offset carries every one of them off its knot. These
/// figures were measured on 2026-10-12 with an uncommitted probe under an
/// unbounded budget; from outside, only that file's m = 64, m = 1024 and
/// m = 2048 rows guard them. This budget is three times the m = 64 rows'
/// steepest figure (1314) and five times the corpus's (826). A carrier
/// whose first composite has more spans than this is read on that hull
/// alone; the one such carrier measured, a dome arc at ε 1e-14 over
/// 4242 to 14 814 spans, reads its lowest bound there.
///
/// The analytic rung-3 limb counts every part of its lane's composite,
/// which covers the carrier's whole net whatever the edge's interval
/// reads, so a long carrier shared by many edges spends nearly the whole
/// budget on its first hull and gets few rounds or none. Measured once,
/// on 2026-10-11, with a temporary probe in `net_offset_sup` over the
/// same four ci profiles: 94 calls, all deciding on their first hull (89
/// cleared, 5 on a break's value), the largest costing 4080 parts.
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`):
/// a limb refused on a bound that spent it is refitted on more samples
/// ([`super::refine`]), and an open branch's cubic is marched in its place
/// ([`super::ends`]). So the bound picks which carrier is certified, and a
/// certificate at rest is asked under the same one.
// work-bound: construction — the carrier is refitted on more samples, or its branch marched in its place
pub const SSI_HULL_WORK: usize = 4096;

/// The most breaks limb 2's rounds add to its composite in all. A
/// round that would pass it halves its worst spans up to it. Under the
/// unbounded budget of [`SSI_HULL_WORK`]'s measurement the corpus's
/// calls that decided by subdividing took at most 348 cuts, and the
/// adversarial wall clears at 38 (42) cuts for m = 64, 254 (324) for
/// m = 256 and 1432 (2444) for m = 1024 at the default ε, and at 218
/// (342), 986 (1494) and 4058 (6102) at ε 1e-6 (the same probe as
/// [`SSI_HULL_WORK`]'s figures): this many clear every m = 64 row and
/// are spent on m = 1024, and on the steepest m = 256 rows at 1e-6.
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`):
/// a limb refused with these spent is refitted, or its branch marched, as
/// one that spent [`SSI_HULL_WORK`] is, so the number picks which carrier
/// is certified.
// work-bound: construction — as `SSI_HULL_WORK`: a refitted carrier or a marched branch
pub const SSI_HULL_CUTS: usize = 1024;

/// Where a hull limb's subdivision stopped.
pub(crate) enum Subdivided<P = ()> {
    /// On the bound over the whole carrier, and what ended the rounds
    /// there: the bound cleared the band's zero
    /// ([`crate::BoundStop::Cleared`]), or the crate's stop rule ended
    /// them first ([`crate::BoundStop::Stall`], [`crate::BoundStop::Work`]).
    /// The hull is the round's with the lowest bound.
    Bound(Hull<P>, crate::BoundStop),
    /// On a break whose value is certified past the band's zero.
    Value {
        hull: Hull<P>,
        /// The break.
        at: f64,
        /// The certified lower bound on the value there, in metres.
        floor: f64,
    },
}

/// **Limb 2, subdivided until it decides** (C2.2), for every door that
/// states it: the search's two arms here, and the analytic rung-3
/// certificate's distance bound
/// ([`crate::pcurve_cache::limb2_offset_sup`]). `hull` builds a
/// round's hull with its argument's breaks added. The composite's
/// uncleared spans are halved, worst bound first, round by round, until
/// its bound clears the band's zero, or a break's certified value lies
/// past it, or it stops on the kernel's stop rule ([`geom_core::descent`]):
/// its rounds stall against the lowest bound over the whole carrier, or
/// the next round would pass [`SSI_HULL_WORK`] (the cumulative budget),
/// or no span is left to halve under [`SSI_HULL_CUTS`]; or
/// the bound over the whole carrier is refused. An idle round takes no
/// action of its own here: the next round halves the worst spans as any
/// round does. Every round's bound is certified, so the limb is read on
/// the lowest. That is a bound which stopped falling, not a floor; the
/// stop that ended the rounds rides the result ([`crate::BoundStop`]),
/// and a refusal on the bound names it.
/// Every round's hull is the composite's own, cut from each Bézier segment's row
/// ([`CurveCertData::with_breaks`], the surface residual's extra
/// breaks), so each piece's coefficients enclose that piece and no cut
/// compounds another's width.
///
/// Each round recomputes the whole composite, the cleared spans too:
/// the implicit composite is channel algebra over every span of its
/// rows (`compose`'s `ch_*` steps), so a span-restricted round would
/// thread a span mask through that algebra, and the tensor residual,
/// whose spans are composed one by one, would need a public door of its
/// own that only this caller reads. A round costs its hull's
/// [`Hull::work`].
///
/// Four outcomes follow from that and are the code's, not accidents:
/// - a first hull whose composite already costs more than
///   [`SSI_HULL_WORK`] (its work plus the round's cuts) gets no round at
///   all, so a refusal on its bound is a refusal on an unsubdivided
///   carrier;
/// - a later round whose bound is NaN stops the subdivision on the
///   lowest certified bound before it, so the limb refuses on that
///   bound and does not escalate (only a NaN first hull reaches the
///   caller as NaN);
/// - a round whose bound equals the lowest counts as idle, and the
///   older hull is kept;
/// - a `+∞` bound is not idle while no round's bound is finite. It is
///   reachable where the composite's arithmetic overflows: interval
///   enclosures may be unbounded, and a part's metres bound and `sup_bound`
///   then answer `+∞`. A run of such hulls halves every span each round
///   until a work bound stops it: from one span, 12 hulls and 3072 spans
///   recomputed, ended by [`SSI_HULL_CUTS`]. That is what the rows
///   spending this budget cost, 0.34 to 1.22 s each in release
///   (`ssi_limb3_one_arc`'s grid at `m = 2048`, 2026-10-12).
pub(crate) fn subdivide<P, E>(
    hull: impl Fn(&[f64]) -> Result<Hull<P>, E>,
    band: Band,
) -> Result<Subdivided<P>, E> {
    use crate::BoundStop;
    let mut cuts: Vec<f64> = Vec::new();
    let mut descent: Option<Descent<Hull<P>>> = None;
    let mut work = Counter::new(Allowed::fixed(Cap::new(
        &Counted {
            name: "ssi_hull_work",
            unit: "parameter-span hulls",
        },
        SSI_HULL_WORK,
    )));
    let search = geom_core::work::Search::open();
    loop {
        search.round();
        let h = hull(&cuts)?;
        if clears(h.sup, band) {
            return Ok(Subdivided::Bound(h, BoundStop::Cleared));
        }
        // Against a NURBS operand the value is the bound's own quantity
        // at a point, a bound on the miss and not the miss: past the
        // band it still proves no bound over a span holding the break
        // can clear, so the limb stops here as on the analytic arm, and
        // only its ending differs ([`SsiLimb::HullValueChart`]).
        if let Some((at, floor)) = h.past(band) {
            return Ok(Subdivided::Value { hull: h, at, floor });
        }
        let mut next = h.to_halve(band);
        // Nothing left to halve, or a refused (NaN) bound, which steers
        // nothing: the loop's own exhaustion. A NaN never lowers the
        // lowest bound, so a later round's NaN stops on the earlier
        // certified hull.
        let exhausted = next.is_empty() || h.sup.is_nan();
        next.truncate(SSI_HULL_CUTS - cuts.len());
        // On the first hull nothing is spent, so a composite over the
        // budget stops here unsubdivided.
        let cost = h.work + next.len();
        let wall = (next.is_empty() || !work.admits(cost)).then_some(());
        let rounds = Descent::after(descent.take(), h.sup, h);
        // Every stop reads the limb on the lowest hull; which one spoke
        // rides the result for the refusal's story.
        if let Some(stop) = rounds.stop(exhausted, wall) {
            let stop = match stop {
                Stop::Stall => BoundStop::Stall,
                Stop::Wall(()) => BoundStop::Work,
            };
            return Ok(Subdivided::Bound(rounds.into_lowest().1, stop));
        }
        descent = Some(rounds);
        cuts.extend(next.iter().map(|s| s.mid()));
        cuts.sort_by(f64::total_cmp);
        work.spend(cost);
    }
}

/// One arm of limb 2: the predicates it decides its bound and its value
/// at, and the limb a refusal on the value names.
pub(crate) struct HullArm {
    /// The bound's predicate.
    sup: SectionLimbRead,
    /// The limb a refusal on the bound names.
    sup_limb: SsiLimb,
    /// The value's predicate.
    value: SectionLimbRead,
    /// The limb a refusal on the value names.
    value_limb: SsiLimb,
}

/// Limb 2 against an analytic operand: its value at a break is the
/// reader's lower bound on the carrier's distance there, in metres.
const ANALYTIC_HULL: HullArm = HullArm {
    sup: SectionLimbRead::HullSup,
    sup_limb: SsiLimb::HullSup,
    value: SectionLimbRead::HullValue,
    value_limb: SsiLimb::HullValue,
};

/// Limb 2 against a NURBS operand: its value at a break is the bound's
/// quantity at a point.
pub(crate) const CHART_HULL: HullArm = HullArm {
    sup: SectionLimbRead::HullSupChart,
    sup_limb: SsiLimb::HullSupChart,
    value: SectionLimbRead::HullValueChart,
    value_limb: SsiLimb::HullValueChart,
};

/// [`CHART_HULL`] at a break where the carrier is on the surface: a
/// refusal on the value there names the pcurve's own miss.
const CHART_IMAGE_HULL: HullArm = HullArm {
    value_limb: SsiLimb::ImageMiss,
    ..CHART_HULL
};

/// **A wall image's miss of its foot path at its finest, as limb 2 reads
/// it** at a break where the miss is the image's
/// ([`SsiLimb::ImageMiss`], [`CHART_IMAGE_HULL`]'s value). `miss` is the
/// largest the image sampled midway between its feet: a reading, not a
/// bound. The image is refused at its finest whatever the reading says,
/// so this only names the refusal: [`SsiError::CertificateLimb`] where
/// the reading decides (past the band, or within it), and
/// [`SsiError::CertificateEscalated`] in the band.
///
/// The reading is read off the log (ledger row F56,
/// `docs/predicate-dimension-audit.md`), under its own name and not limb
/// 2's (`SectionLimbRead::HullValueChart`): it states nothing, the refusal being
/// made already, and logged it would put a verdict, or an escalation,
/// beside the certificate's own, as F21's tell would.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, refusal (ledger row F56): the wall image's miss only names the refusal the image has already made"
)]
pub(crate) fn image_miss(miss: f64, band: Band) -> SsiError {
    let limb = CHART_IMAGE_HULL.value_limb;
    match geom_core::k_stats::check_unlogged(SectionLimbRead::WallImageMiss, miss, band, "F56") {
        Ok(_) => SsiError::CertificateLimb {
            limb,
            margin: MarginDiag::value(miss),
        },
        Err(cause) => SsiError::CertificateEscalated {
            limb,
            cause: cause.erased(),
        },
    }
}

/// **Whether a carrier's point stands off a wall past the band**, as
/// limb 1 reads a foot ([`SsiLimb::OnLocus`]): `distance` is the
/// carrier's distance from its foot on the wall. `None` where the band
/// holds it, decided zero or read in the band, which limb 2 then bounds
/// through the image; the refusal where it is decided past the band, or is
/// no number.
///
/// A steering read, off the log (ledger row F57,
/// `docs/predicate-dimension-audit.md`), under its own name and not limb
/// 1's (`SectionLimbRead::OnLocusFoot`): it chooses where the image's path goes and
/// whether the image is attempted, and limb 2 decides the carrier against
/// the image on the certificate's own predicate. A reading in the band goes
/// on, and limb 2's own reading is the one a node keeps.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F57): a steering read of the image's path, which limb 2 decides again over the whole image"
)]
pub(crate) fn off_wall(distance: f64, band: Band) -> Option<SsiError> {
    let limb = SsiLimb::OnLocus;
    match geom_core::k_stats::check_unlogged(
        SectionLimbRead::WallImageOffWall,
        distance,
        band,
        "F57",
    ) {
        Ok(Sign::Zero) => None,
        Ok(_) => Some(SsiError::CertificateLimb {
            limb,
            margin: geom_core::MarginDiag::value(distance),
        }),
        Err(cause) if cause.source().margin.is_invalid() => Some(SsiError::CertificateEscalated {
            limb,
            cause: cause.erased(),
        }),
        Err(_) => None,
    }
}

/// Limb 2's verdict on where [`subdivide`] stopped, and its bound: the
/// bound or the break's value, each decided at `arm`'s predicate.
/// The bounds are `f64`s, decided at the caller's scalar as bounds
/// ([`Margin::at_most`], [`DistanceFloor::bound`]).
pub(crate) fn hull_limb<T: Decide>(
    arm: &HullArm,
    stopped: Subdivided,
    reach: f64,
    band: Band,
    at: &mut Refused,
) -> Result<f64, SsiError> {
    let hull = match stopped {
        Subdivided::Bound(hull, _) => hull,
        Subdivided::Value { hull, at: t, floor } => {
            let missed = decide_apart(arm.value, DistanceFloor::<T, _>::bound(floor), band);
            at.spans.push(RefusedSpan { lo: t, hi: t });
            hull.uncleared(band, &mut at.spans);
            miss_verdict(arm.value_limb, floor_read(missed), floor, at)?;
            hull
        }
    };
    let bound = if reach == 0.0 {
        hull.sup
    } else {
        certified_hi(
            Interval::from_bounds(hull.sup, hull.sup) + Interval::from_bounds(reach, reach),
        )
    };
    let decided = decide_reported(arm.sup, Margin::<T>::at_most(bound), band);
    if locatable(&decided) {
        hull.uncleared(band, &mut at.spans);
    }
    bound_verdict(arm.sup_limb, decided.map_err(Escalation::erased), bound, at)?;
    Ok(bound)
}

/// **How a 2-D image lies past its spline chart's knot rectangle**
/// ([`chart_escape`]): what the composite must be told before it reads
/// the chart, and what [`chart_domain_limb`] decides.
pub(crate) struct ChartEscape {
    /// The channels `[u, v]` the net closes in ([`NetClosure`]) and the image
    /// leaves the rectangle in: there the chart is the net
    /// a whole number of domain lengths back, and the composite reads it so
    /// ([`tensor::SurfaceCertData::closed_in`]).
    pub(crate) closed: [bool; 2],
    /// A certified bound on how far the image leaves the rectangle in its
    /// other channels, in metres; zero where it does not.
    reach: f64,
    /// The pieces that leave it there.
    escaped: Vec<Escaped>,
    /// The rectangle, `[u, v]`.
    domain: [(f64, f64); 2],
}

impl ChartEscape {
    /// The chart parameter a foot search at the image's point `p` starts
    /// from: `p`, taken back into the domain of a closed channel by whole
    /// lengths of it. A start, which decides nothing.
    fn seed(&self, p: geom_core::Point2<f64>) -> [f64; 2] {
        core::array::from_fn(|channel| {
            let x = [p.x, p.y][channel];
            if self.closed[channel] {
                crate::chart_cover::search_start(x, self.domain[channel])
            } else {
                x
            }
        })
    }
}

/// An escape past `chart`'s rectangle, in each channel, as metres at the
/// chart's sup arms, rounded up; zero for none. The arms are read once, and
/// only for an escape. A bound, where `chart_cover`'s `Past::over` is a
/// scalar for the band to decide.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the metre of limb 2's hold
pub(crate) fn escape_meter<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
) -> impl Fn((f64, f64)) -> f64 {
    let at = |x: f64| Interval::from_bounds(x, x);
    let arms = geom_core::work::OnceHere::new();
    move |(over_u, over_v)| {
        if (over_u, over_v) == (0.0, 0.0) {
            return 0.0;
        }
        let &(arm_u, arm_v) = arms.get_or_init(|| {
            let (arm_u, arm_v) = chart.stretch_sup();
            (certified_hi(arm_u.get()), certified_hi(arm_v.get()))
        });
        certified_hi(at(arm_u) * at(over_u) + at(arm_v) * at(over_v))
    }
}

/// `chart`'s knot rectangle, `[u, v]`: the largest every member of an
/// enclosed domain holds, so an escape past it is never understated.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the rectangle limb 2 holds an image to
fn rectangle<T: Decide + Bounds>(chart: &NurbsSurface<T>) -> [(f64, f64); 2] {
    [chart.knot_values_u(), chart.knot_values_v()].map(|knots| {
        let (lo, hi) = knots.domain();
        (certified_hi(lo), certified_lo(hi))
    })
}

/// **Where `image` leaves `chart`'s knot rectangle over `span`**: the one
/// reading of it for limb 2 and the fitted pcurve door. The chart comes with
/// the channels it closes in: a closed channel's window past the rectangle is
/// no escape, and the image is cut no further for it. The reach in the other
/// channels is `span`'s alone.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`] for an image whose enclosures
/// refuse.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: where the image lies past its chart knot
// rectangle, read by limb 2 and the fitted pcurve door, at the same bound
pub(crate) fn chart_escape<T: Decide + Bounds + CertifiedEnclosure>(
    image: CurveOperand<'_>,
    span: (f64, f64),
    (chart, closure): (&NurbsSurface<T>, NetClosure),
    band: Band,
) -> Result<ChartEscape, SsiError> {
    let metered = escape_meter(chart);
    let domain = rectangle(chart);
    // The composite reads the image's whole net, which an edge cut from a
    // longer one shares, so a channel is left by any of it and not by the
    // span alone.
    let whole = CurveCertData::enclosed(image.0, image.1, image.2);
    let leaves = |channel: usize| {
        let (d0, d1) = domain[channel];
        let (_, spans) = whole.as_ref().map_or_else(
            |_| Default::default(),
            |whole| whole.coordinate_spans(channel),
        );
        let held = |x: &Interval| x.ends().is_some_and(|x| d0 <= x.lo() && x.hi() <= d1);
        !spans.iter().all(held)
    };
    let closed = [(0, crate::ChartAxis::U), (1, crate::ChartAxis::V)]
        .map(|(channel, axis)| closure.along(axis) && leaves(channel));
    let (over, escaped) = image_escape(
        image,
        span,
        domain,
        |channel| closed[channel],
        |past| clears(metered(past), band),
    )
    .ok_or(SsiError::UnsupportedCertificate {
        what: "the image's coordinates have no certified enclosure over the edge's \
               interval, so nothing holds it to its chart's knot rectangle",
    })?;
    Ok(ChartEscape {
        // A channel the image nowhere leaves is read on the rectangle, where
        // the two readings are one and no seam's gap is charged.
        closed,
        reach: metered(over),
        escaped,
        domain,
    })
}

/// **How far `image` runs past the seams of the channels `chart` closes
/// in**, over its whole domain, in metres at the chart's sup arms: a
/// certified upper bound, zero where it stays on the knot rectangle in
/// them, and `None` where an enclosure of the image refuses. The bound a
/// reader of the net on its own domain owes, the mirror of
/// [`ChartEscape`]'s reach in the channels that do not close.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the escape reading limb 2 makes, of the
// channels it leaves out, for the trimmed quadrature lane
pub(crate) fn past_the_seams<T: Decide + Bounds + CertifiedEnclosure>(
    image: CurveOperand<'_>,
    chart: &NurbsSurface<T>,
    band: Band,
) -> Option<f64> {
    let metered = escape_meter(chart);
    let axes = [crate::ChartAxis::U, crate::ChartAxis::V]
        .map(|axis| (axis, geom_core::work::OnceHere::new()));
    let open = |channel: usize| {
        let (axis, open) = &axes[channel];
        *open.get_or_init(|| !crate::spline_net_closes(chart, *axis, band))
    };
    let (over, _) = image_escape(
        image,
        image.0.domain(),
        rectangle(chart),
        open,
        // Only the bound is wanted and not where it is reached, so no piece
        // is cut whose last halving did not lower it.
        |_| true,
    )?;
    Some(metered(over))
}

/// **Limb 2's hold of the image to its chart's knot rectangle**: how far
/// it leaves the rectangle in a channel the net does not close in, in
/// metres, decided at `SectionLimbRead::ChartDomain` and refused under `arm`'s bound
/// limb; zero where it stays inside, and nothing decided. Off the
/// rectangle in such a channel the composite reads the boundary cell's
/// polynomial extension (`geom_core::spline::compose::tensor`, "Domain
/// posture"), which is no point of the chart, so the hull bound says
/// nothing there: a carrier past the wall's rim between two of the image's
/// nodes, and on the extension, would clear it. The escape is metered at
/// the chart's sup arms, so it bounds how far the extension's point is
/// from the chart's own, and an escape inside the band is the reach
/// [`hull_limb`] adds to the hull bound, as the iso lanes'
/// `IsoImageRead::Domain` adds theirs. A closed channel holds nothing: the
/// composite reads the chart itself past its seam ([`ChartEscape::closed`]).
/// A refusal refinement can locate is located on the pieces that escape,
/// as the hull limb's is on its uncleared ones: the image shares the
/// carrier's parameter.
///
/// # Errors
///
/// [`SsiError::CertificateEscalated`] for an escape that is not zero to
/// tolerance: the bound does not show that the image leaves the rectangle.
pub(crate) fn chart_domain_limb<T: Decide>(
    escape: &ChartEscape,
    arm: &HullArm,
    band: Band,
    at: &mut Refused,
) -> Result<f64, SsiError> {
    let reach = escape.reach;
    if reach == 0.0 {
        return Ok(0.0);
    }
    let decided = decide_reported(
        SectionLimbRead::ChartDomain,
        Margin::<T>::at_most(reach),
        band,
    );
    if locatable(&decided) {
        at.spans.extend(
            escape
                .escaped
                .iter()
                .map(|e| RefusedSpan { lo: e.lo, hi: e.hi }),
        );
    }
    bound_verdict(arm.sup_limb, decided.map_err(Escalation::erased), reach, at).inspect_err(
        |_| {
            if let Some(refusal) = at.refusal.as_mut() {
                refusal.rectangle = true;
            }
        },
    )?;
    Ok(reach)
}

/// The halvings [`image_escape`] cuts a piece by while its enclosure
/// leaves the rectangle.
///
/// An escape read past the band refuses the carrier's image, and the branch is
/// refitted on more samples, or marched where the candidate was the Hermite's.
// work-bound: construction — the branch is refitted on more samples, or marched in the candidate's place
const ESCAPE_ROUNDS: usize = 16;

/// A piece of an image whose enclosure leaves the rectangle: its
/// parameter interval and its escape past each channel.
struct Escaped {
    lo: f64,
    hi: f64,
    past: (f64, f64),
}

/// **Certified upper bounds of a 2-D image's escape past the rectangle
/// `domain`** over the pieces of its Bernstein form that meet `span`, in
/// the channels its reader holds (`exempt`, asked of a channel only once
/// a piece leaves the rectangle in it, names the others):
/// each piece's coordinate enclosure
/// ([`geom_core::spline::compose::CurveCertData::coordinate_spans`]),
/// a piece cut in half while it leaves the rectangle, for
/// [`ESCAPE_ROUNDS`] rounds. The control hull alone over-states an
/// escape by the curve's sag, which halving shrinks quadratically.
/// The rounds also locate a true escape, so a refusal is placed on the
/// pieces over it. A piece whose escape `clears` (metered, within the
/// band's zero) is cut again only while its last halving shrank it
/// below its parent's escape, as [`subdivide`] halves no span that
/// clears: an image that runs along the rectangle's edge leaves it in
/// every enclosure by no more than the composite's outward rounding,
/// which halving does not shrink, and cutting every such piece every
/// round multiplied the pieces by `2^ESCAPE_ROUNDS` for a bound no
/// lower. A piece that escapes where its parent did not is not cut
/// either.
/// Beside the bounds, the last round's pieces that leave it. `None`
/// where an enclosure refuses.
fn image_escape(
    (knots, weights, coords): CurveOperand<'_>,
    (lo, hi): (f64, f64),
    domain: [(f64, f64); 2],
    exempt: impl Fn(usize) -> bool,
    clears: impl Fn((f64, f64)) -> bool,
) -> Option<((f64, f64), Vec<Escaped>)> {
    let at = |x: f64| Interval::from_bounds(x, x);
    let past = |channel: usize, x: Interval| {
        let (d0, d1) = domain[channel];
        let below = certified_hi(at(d0) - at(certified_lo(x)));
        let above = certified_hi(at(certified_hi(x)) - at(d1));
        let over = max_bound(max_bound(below, above), 0.0);
        if over > 0.0 && exempt(channel) {
            0.0
        } else {
            over
        }
    };
    let mut cuts = vec![lo, hi];
    let mut over = (0.0_f64, 0.0_f64);
    let mut escaped: Vec<Escaped> = Vec::new();
    let mut parents: Vec<Escaped> = Vec::new();
    for round in 0..=ESCAPE_ROUNDS {
        let data = CurveCertData::enclosed(knots, weights, coords)
            .ok()?
            .with_breaks(&cuts);
        let (breaks, us) = data.coordinate_spans(0);
        let (_, vs) = data.coordinate_spans(1);
        over = (0.0, 0.0);
        core::mem::swap(&mut parents, &mut escaped);
        escaped.clear();
        for ((ends, eu), ev) in breaks.windows(2).zip(&us).zip(&vs) {
            let (a, b) = (ends[0], ends[1]);
            if b <= lo || hi <= a {
                continue;
            }
            if !(eu.is_certified() && ev.is_certified()) {
                return None;
            }
            let (pu, pv) = (past(0, *eu), past(1, *ev));
            if pu.is_nan() || pv.is_nan() {
                return None;
            }
            over = (over.0.max(pu), over.1.max(pv));
            if pu > 0.0 || pv > 0.0 {
                escaped.push(Escaped {
                    lo: a,
                    hi: b,
                    past: (pu, pv),
                });
            }
        }
        if escaped.is_empty() || round == ESCAPE_ROUNDS {
            break;
        }
        // A piece that clears is cut again only while it shrank. A round's pieces
        // each lie inside one of the last round's, and
        // both lists run in parameter order: the parent is the last of
        // the previous round's escaped pieces starting at or before it.
        let shrank = |e: &Escaped| {
            if round == 0 || !clears(e.past) {
                return true;
            }
            let at = parents.partition_point(|p| p.lo <= e.lo);
            let parent = at
                .checked_sub(1)
                .map(|i| &parents[i])
                .filter(|p| e.hi <= p.hi)
                .map_or(0.0, |p| p.past.0.max(p.past.1));
            e.past.0.max(e.past.1) < parent
        };
        let before = cuts.len();
        cuts.extend(
            escaped
                .iter()
                .filter(|e| shrank(e))
                .map(|e| geom_core::bracket_mid((e.lo, e.hi))),
        );
        if cuts.len() == before {
            break;
        }
    }
    Some((over, escaped))
}

/// The uniform breaks limb 2's composite is cut at: the carrier domain's
/// grid ([`spans_grid`]) clear of the interior knots of EITHER curve,
/// since the composite merges both curves' knots into its break list.
pub(crate) fn chart_breaks(carrier: &KnotVector, pcurve: &KnotVector) -> Vec<f64> {
    spans_grid(carrier.domain(), &[carrier, pcurve])
}

/// One link of limb 3's cover of a carrier: an enclosure of the carrier
/// over `span`, the axis its slices are square to, and the link of the
/// first cover it is the whole or a part of.
#[derive(Clone, Copy, Debug)]
struct Link<T: Real> {
    raw: Box3,
    e: Vec3<T>,
    span: (f64, f64),
    base: usize,
}

/// A link as a reader takes it: its box, its axis and its span.
pub(crate) type ChainBox<T> = (Box3, Vec3<T>, (f64, f64));

/// **A span of the carrier as its Bernstein rows**: the span, and over
/// it the homogeneous channels `w·x`, `w·y`, `w·z` and the weights `w`,
/// which a part of the span is restricted from.
struct SpanRows {
    span: (f64, f64),
    rows: [Vec<Interval>; 4],
}

impl SpanRows {
    /// The control hull of the carrier over `part` of the span: each
    /// row restricted to it ([`split_restrict`], whose roundings the
    /// link's pad absorbs), de-homogenized and hulled. `None` where a row
    /// or the quotient is refused.
    fn part(&self, part: (f64, f64)) -> Option<Box3> {
        let [x, y, z, w] = &self.rows;
        let w = split_restrict(w, self.span, part);
        let cartesian =
            |channel: &[Interval]| dehomogenize(&split_restrict(channel, self.span, part), &w);
        let (x, y, z) = (cartesian(x)?, cartesian(y)?, cartesian(z)?);
        let mut points = x.iter().zip(&y).zip(&z).map(|((x, y), z)| Box3 {
            x: *x,
            y: *y,
            z: *z,
        });
        let first = points.next()?;
        Some(points.fold(first, Box3::hull))
    }
}

/// **How much limb 3's cover may halve, per box of the carrier's first
/// reading** (`geom_core::descent`'s cumulative budget, in boxes halved over
/// every round of one rung's cover). A box all of whose parts stay no
/// graph is halved `1 + 2 + 4 + 8 = 15` times before its parts are a
/// sixteenth of it, so sixteen a box lets every box of a chain be cut
/// that far, and the bound grows with the chain.
///
/// A rung whose cover spends it is not proved, and the climb goes on to a
/// narrower tube, so it picks the tube that a certificate records.
// work-bound: construction — the climb goes on to a narrower tube, which the certificate records
const COVER_PER_BOX: usize = 16;

/// The least that the cover may halve, in boxes: a short chain
/// follows one near-tangent box down as far as a long one does.
///
/// A short chain that spends it leaves its rung unproved, and the climb
/// goes on to a narrower tube, so it picks the tube that a certificate
/// records.
// work-bound: construction — the climb goes on to a narrower tube, which the certificate records
const COVER_FLOOR: usize = 1 << 11;

/// **Why limb 3 stopped halving a rung's cover short of a graph**
/// (`geom_core::descent`), named by the refusal of a carrier no rung of
/// which is one ([`SsiError::TubeStraddles`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverStop {
    /// Some box that is no graph is not to be halved, so the rung
    /// cannot prove and nothing more is halved: the box is no wider than
    /// the rung, or the rung's box about the carrier's point at the
    /// middle of its span is itself no graph (its padding holds it,
    /// which halving its span does not narrow), or it has no halves (its
    /// span's midpoint is one of its ends, or a half's hull is refused).
    Padding,
    /// The widest box still to halve stopped narrowing over two rounds
    /// running. Every halving narrows a box whose hull reads, and one
    /// that cannot be halved stops the loop as [`Self::Padding`], so no
    /// row reaches this: it is `geom_core::descent`'s backstop, kept so the
    /// loop's end does not rest on that argument.
    Stall,
    /// The next round would pass the work bound: sixteen halvings a box
    /// of the carrier's first cover, 2048 at least. The climb goes on to
    /// a narrower rung, so the bound is part of the construction.
    Work,
}

impl core::fmt::Display for CoverStop {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Padding => {
                "a box that is no graph was held by the rung's padding, or had no halves"
            }
            Self::Stall => "the widest box still to halve stopped narrowing",
            Self::Work => "the cover's work bound was reached",
        })
    }
}

/// **The clause a tube refusal ends with where its chain was halved**:
/// `"; the chain was halved until <stop>"`, and nothing for a chain that
/// is not halved (a chart arm's).
pub(crate) struct HalvedUntil(pub(crate) Option<CoverStop>);

impl core::fmt::Display for HalvedUntil {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.0 {
            Some(stop) => write!(f, "; the chain was halved until {stop}"),
            None => Ok(()),
        }
    }
}

/// A link of a rung's cover as [`CoverBase::at`] reads it: its graph
/// quantity's [`Clearance`] at the rung (`None` where its enclosure is
/// refused), and whether it is still to halve ([`CoverBase::open`]).
struct Read<T: Real> {
    link: Link<T>,
    clearance: Option<Clearance>,
    open: bool,
}

impl<T: Real> Read<T> {
    fn is_graph(&self) -> bool {
        is_graph(self.clearance)
    }
}

/// Whether a box's reading proves it a graph: a clearance, not a
/// straddle, and not a refused enclosure.
fn is_graph(clearance: Option<Clearance>) -> bool {
    clearance.and_then(Clearance::clear).is_some()
}

/// One rung's cover: its links, and why its halving stopped where some
/// link is no graph.
struct Cover<T: Real> {
    links: Vec<Link<T>>,
    /// Each link's box as the chain proves it: its hull padded by its
    /// own pad ([`NodeCubes::pad`]), or a node's cube.
    padded: Vec<Box3>,
    /// The links' least [`Clearance`] ([`Clearance::least`]), a straddle
    /// where one is no graph; `None` where a link's enclosure is refused.
    clearance: Option<Clearance>,
    stop: Option<CoverStop>,
}

/// How long a link of the narrow rung's first cover may be, against the
/// longest side of the box about the whole carrier
/// ([`CoverBase::shortened`]).
const NARROW_LINK: f64 = 1.0 / 200.0;

/// The most parts one link is cut into for that: more than a link as long
/// as the carrier's box needs, one longer staying whole.
// work-bound: construction — the link stands on fewer parts than its length asks
const NARROW_PARTS: u32 = 256;

/// **Limb 3's cover of a carrier** (C2): one box per span of its
/// [`refined_net`], the hull of the span's own Bézier points (containment
/// by the convex-hull property, positive weights making the rational basis
/// a partition of unity; the net's window over the span would hold the
/// spans beside it too), and at a rung, the parts those spans are halved
/// into ([`Self::at`]). The carrier is read and never changed: a part is
/// a piece of the same curve over half the span.
struct CoverBase<'a, T: CertifiedBounds> {
    carrier: &'a NurbsCurve3<T>,
    /// The first cover's links.
    links: Vec<Link<T>>,
    /// Each first link's span as its rows, in the links' order.
    spans: Vec<SpanRows>,
}

// bounds: rung3 — M6-2, the SSI rung-3 certificate: the R3 chain's builder, on CoverBase's block
impl<'a, T: Decide + Bounds + CertifiedEnclosure> CoverBase<'a, T> {
    /// A refused insertion chain gives an EMPTY cover, which limb 3
    /// reads as a definite refusal (no box, so nothing banked).
    fn of(carrier: &'a NurbsCurve3<T>) -> Self {
        let mut out = Self {
            carrier,
            links: Vec::new(),
            spans: Vec::new(),
        };
        let Some((kv, coords, homogeneous, weights)) = refined_net(
            carrier.knots_f64_interim(),
            &carrier.certified_weights(),
            &carrier.certified_coords(),
        ) else {
            return out;
        };
        let kv = &kv;
        // One pair per channel, minted once outside the span walk. The
        // net and the vector come from one insertion chain, so the count
        // relation holds by construction and the refusal arm is
        // unreachable; it too leaves the cover EMPTY.
        let [x, y, z] = &coords;
        let [hx, hy, hz] = &homogeneous;
        let (Some(cx), Some(cy), Some(cz)) =
            (kv.with_coeffs(x), kv.with_coeffs(y), kv.with_coeffs(z))
        else {
            return out;
        };
        let (Some(hx), Some(hy), Some(hz), Some(hw)) = (
            kv.with_coeffs(hx),
            kv.with_coeffs(hy),
            kv.with_coeffs(hz),
            kv.with_coeffs(&weights),
        ) else {
            return out;
        };
        for index in kv.first_span()..=kv.last_span() {
            // Emptiness check and window construction are one step; the
            // channels share the vector, so they refuse alike.
            let (Some(wx), Some(wy), Some(wz)) = (cx.span(index), cy.span(index), cz.span(index))
            else {
                continue;
            };
            let span = (kv.knots()[index], kv.knots()[index + 1]);
            let raw = Box3 {
                x: wx.hull(),
                y: wy.hull(),
                z: wz.hull(),
            };
            // The span's own Bézier segment, channel by channel. A
            // channel that does not read leaves the span no rows, and
            // its link no halves.
            let ends = (
                Interval::from_bounds(span.0, span.0),
                Interval::from_bounds(span.1, span.1),
            );
            let rows = [hx, hy, hz, hw].map(|channel| {
                channel
                    .span(index)
                    .and_then(|window| window.restrict(ends).ok())
                    .unwrap_or_default()
            });
            let rows = SpanRows { span, rows };
            // The span's own piece: the window's hull takes in the control
            // points of the spans beside it, a quintic's two on each side.
            let raw = rows.part(span).unwrap_or(raw);
            out.links.push(out.link(raw, span, out.spans.len()));
            out.spans.push(rows);
        }
        out
    }

    /// **The first cover with each link cut into as many equal parts as
    /// bring it within [`NARROW_LINK`] of the carrier**, each in the hull
    /// of its own piece of the span, less a node end's, which is its cube's:
    /// what the narrow rung is read over, since the pad read off that rung
    /// is as wide as its boxes are long, however long the spans the carrier
    /// is stored on. A link whose parts
    /// do not read stays whole.
    fn shortened(mut self, nodes: CubeHalves) -> Self {
        let whole = self.links.iter().map(|l| l.raw).reduce(Box3::hull);
        let longest = NARROW_LINK * whole.map_or(f64::NAN, Box3::width);
        let last = self.links.len().saturating_sub(1);
        self.links = (self.links.iter().enumerate())
            .flat_map(|(i, link)| {
                let cube = (i == 0 && nodes[0].is_some()) || (i == last && nodes[1].is_some());
                let width = link.raw.width();
                // A NaN width or share reads no part.
                let parts = (1..=NARROW_PARTS)
                    .find(|n| width <= longest * f64::from(*n))
                    .filter(|_| !cube);
                parts
                    .and_then(|n| self.parts(link, n))
                    .unwrap_or_else(|| vec![*link])
            })
            .collect();
        self
    }

    /// `link` cut into `n` parts of equal span, `None` where two cuts are
    /// one parameter or a part's hull is refused.
    fn parts(&self, link: &Link<T>, n: u32) -> Option<Vec<Link<T>>> {
        let (lo, hi) = link.span;
        let rows = self.spans.get(link.base)?;
        let at = |k: u32| match k {
            0 => lo,
            k if k == n => hi,
            k => lo + (hi - lo) * (f64::from(k) / f64::from(n)),
        };
        (0..n)
            .map(|k| {
                let span = (at(k), at(k + 1));
                (span.0 < span.1).then(|| Some(self.link(rows.part(span)?, span, link.base)))?
            })
            .collect()
    }

    /// The link of `raw` over `span`. Its axis is the carrier's own
    /// tangent at the span's midpoint, normalized: any direction
    /// transverse to the solution set works, and this is the natural
    /// one.
    ///
    /// No `n > 0.0` guard: it would be a value branch, which generic
    /// evaluation code may not take (Q1). A degenerate span (zero-length
    /// tangent) divided by zero poisons `e`, the graph quantity's
    /// enclosure is refused with it, and the probe reads that rung as
    /// unprobed ([`tube_margin`]).
    fn link(&self, raw: Box3, span: (f64, f64), base: usize) -> Link<T> {
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place: a
        //   cover link's span midpoint where its box's axis is read: a direction the certificate
        //   holds for whichever one it is handed
        let t = self
            .carrier
            .deriv(T::from_f64(geom::mid_param(span.0, span.1)));
        Link {
            raw,
            e: t.normalize(),
            span,
            base,
        }
    }

    /// `link`'s two halves at its span's midpoint, `None` where the
    /// midpoint is not strictly inside the span or a half's hull is
    /// refused.
    fn halves(&self, link: &Link<T>) -> Option<[Link<T>; 2]> {
        let (lo, hi) = link.span;
        let mid = geom::mid_param(lo, hi);
        if !(lo < mid && mid < hi) {
            return None;
        }
        let rows = self.spans.get(link.base)?;
        let half = |span| Some(self.link(rows.part(span)?, span, link.base));
        Some([half((lo, mid))?, half((mid, hi))?])
    }

    /// **The cover at the rung `radius`** (C2): the first cover, and
    /// round by round every link still to halve ([`Self::open`]) halved,
    /// until every link is a graph or the loop stops through
    /// `geom_core::descent`:
    ///
    /// - **the rung is lost** ([`CoverStop::Padding`]): some link is no
    ///   graph and not to be halved, so no halving of the others can
    ///   make the chain a graph at this rung, and none is done;
    /// - **the stall** ([`CoverStop::Stall`]): the widest link still to
    ///   halve, which every halving narrows, did not narrow over two
    ///   rounds running;
    /// - **the work bound** ([`CoverStop::Work`]): the next round would
    ///   pass [`COVER_PER_BOX`] halvings a link of the first cover
    ///   ([`COVER_FLOOR`] at least).
    ///
    /// A link whose enclosure is refused measured nothing: the cover is
    /// returned as it stands, its margin `None`.
    ///
    /// It is a function of the carrier, the pair and the rung alone, so
    /// a reader of a certificate's rung re-derives the cover limb 3
    /// proved over ([`noded_chain`]).
    fn at(&self, pair: (&Surface<T>, &Surface<T>), radius: f64, nodes: CubeHalves) -> Cover<T> {
        let cubes = self.cubes(nodes);
        let pad = |raw: Box3| cubes.pad(raw, radius);
        let read = |link: Link<T>| {
            let clearance = box_graph_margin(pair.0, pair.1, link.raw.pad(pad(link.raw)), link.e);
            Read {
                link,
                clearance,
                open: self.open(&link, clearance, pair, pad(link.raw)),
            }
        };
        // A node end's first link is the node's cube, which is never read
        // nor halved: the claim over it is the node's own (C2's node end).
        let ends = cubes.ends(&self.links);
        let Some(ordinary) = ends.and_then(|(from, to)| self.links.get(from..to)) else {
            return Cover {
                links: Vec::new(),
                padded: Vec::new(),
                clearance: None,
                stop: None,
            };
        };
        let ordinary = cubes.trim(ordinary.to_vec(), |l| l.raw, radius);
        let mut links: Vec<Read<T>> = ordinary.into_iter().map(read).collect();
        let mut work = Counter::new(Allowed::fixed(Cap::new(
            &Counted {
                name: "cover_work",
                unit: "boxes halved",
            },
            COVER_FLOOR.max(COVER_PER_BOX.saturating_mul(links.len())),
        )));
        let mut descent: Option<Descent<()>> = None;
        let search = geom_core::work::Search::open();
        let stop = loop {
            search.round();
            let clearance = least_clearance(links.iter().map(|l| l.clearance));
            if clearance.is_none_or(|c| c.clear().is_some()) {
                let links = links.into_iter().map(|l| (l.link, l.clearance)).collect();
                return cubes.close(&self.links, links, None, radius);
            }
            let lost = links.iter().any(|l| !l.is_graph() && !l.open);
            let cost = links.iter().filter(|l| l.open).count();
            let widest = links
                .iter()
                .filter(|l| l.open)
                .map(|l| l.link.raw.width())
                .fold(0.0, f64::max);
            let rounds = Descent::after(descent.take(), widest, ());
            let wall = (!work.admits(cost)).then_some(CoverStop::Work);
            match rounds.stop(lost, wall) {
                Some(Stop::Stall) if lost => break CoverStop::Padding,
                Some(Stop::Stall) => break CoverStop::Stall,
                Some(Stop::Wall(wall)) => break wall,
                None => {}
            }
            descent = Some(rounds);
            work.spend(cost);
            links = cubes.trim(
                links
                    .into_iter()
                    .flat_map(|l| match (l.open, self.halves(&l.link)) {
                        (true, Some(parts)) => Vec::from(parts.map(read)),
                        _ => vec![Read { open: false, ..l }],
                    })
                    .collect(),
                |l| l.link.raw,
                radius,
            );
        };
        let links = links.into_iter().map(|l| (l.link, l.clearance)).collect();
        cubes.close(&self.links, links, Some(stop), radius)
    }

    /// The cubes of the node ends `nodes` records, each about the
    /// carrier's end ([`NodeCubes`]).
    fn cubes(&self, nodes: CubeHalves) -> NodeCubes {
        let end = |k: usize| -> Option<(Box3, f64)> { Some((self.end(k)?.1, nodes[k]?)) };
        NodeCubes {
            at: [end(0), end(1)],
        }
    }

    /// The link at end `k` of the carrier, start first, and the
    /// carrier's end point there as its scalar evaluates it: the point a
    /// node end's cube is about ([`cube_ends`], [`Self::cubes`]).
    fn end(&self, k: usize) -> Option<(&Link<T>, Box3)> {
        let (link, t) = if k == 0 {
            let link = self.links.first()?;
            (link, link.span.0)
        } else {
            let link = self.links.last()?;
            (link, link.span.1)
        };
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a
        //   place: the carrier's end, which its node's cube is about
        let p = self.carrier.eval(T::from_f64(t));
        Some((link, Box3::between(p, p)))
    }

    /// **Whether a link is still to halve at the rung `radius`**: it is
    /// no graph (`clearance`), it is wider than the rung, and its padding
    /// alone does not hold it: the rung's box about the carrier's point
    /// at the middle of its span is a graph across the link's axis.
    ///
    /// That last is a stop rule, not a theorem. The rung's box about the
    /// point lies in every part of the link that holds the point, however
    /// often the link is halved, but a part reads the graph quantity
    /// across its own axis, the carrier's tangent at the part's own
    /// middle, and the one-point form is not monotone under inclusion,
    /// so a part could in principle be a graph where this box, across
    /// the link's axis, is not. None is known: over 1,344 measured
    /// carriers, pairs and rungs the same rungs prove with the hold and
    /// without it. It bears on which rungs prove, never on what a proved
    /// rung claims.
    fn open(
        &self,
        link: &Link<T>,
        clearance: Option<Clearance>,
        (s1, s2): (&Surface<T>, &Surface<T>),
        radius: f64,
    ) -> bool {
        // `radius` is the link's own pad: the rung, narrowed toward a
        // node end ([`NodeCubes::pad`]).
        let wider = link.raw.width().partial_cmp(&radius) == Some(core::cmp::Ordering::Greater);
        if is_graph(clearance) || !wider {
            return false;
        }
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place: a
        //   cover link's span midpoint where the rung's box about the carrier is read: a point the
        //   cover chose, steering only whether the link is halved
        let at = self
            .carrier
            .eval(T::from_f64(geom::mid_param(link.span.0, link.span.1)));
        let about = Box3::between(at, at).pad(radius);
        is_graph(box_graph_margin(s1, s2, about, link.e))
    }
}

/// The half-width of the node cube at each end of an ℝ³ chain, start
/// first, `None` at an end that is not a node ([`SsiTube::Spatial`]).
pub(crate) type CubeHalves = [Option<f64>; 2];

/// **The node cubes of an ℝ³ chain** (C2's node end): at each end that
/// is a node, the carrier's end point as its scalar evaluates it, and
/// the cube's half-width about it.
struct NodeCubes {
    at: [Option<(Box3, f64)>; 2],
}

impl NodeCubes {
    /// The cube at end `k`.
    fn cube(&self, k: usize) -> Option<Box3> {
        self.at[k].map(|(p, half)| p.pad(half))
    }

    /// The range of the first cover's links that are not a node's: all
    /// of them less a node end's link. `None` where a node end leaves
    /// no link beside its cube: a chain of a node's cube alone holds no
    /// arc the tube reads.
    fn ends<L>(&self, links: &[L]) -> Option<(usize, usize)> {
        let from = usize::from(self.at[0].is_some());
        let to = links.len().checked_sub(usize::from(self.at[1].is_some()))?;
        (from < to).then_some((from, to))
    }

    /// **A link's pad at the rung `radius`**: the rung, or less near a
    /// node end. At most [`NODE_PAD_SHARE_R3`] of [`NODE_PAD_SHARE`] of
    /// the hull's distance from the node (of [`NODE_PAD_SHARE_NEAR`]
    /// within [`NODE_PAD_REACH`] of the cube's half-widths), so the tube
    /// narrows box by box toward the node, in proportion to its distance
    /// from it, as the chart chain's does: a copy of [`chart_tube`]'s
    /// rule, kept apart because that one reads a pad per chart axis
    /// through the chart speeds and this one pad in metres.
    fn pad(&self, raw: Box3, radius: f64) -> f64 {
        let mid = |i: Interval| i.middle().unwrap_or(f64::NAN);
        let gap = |side: Interval, c: f64| {
            side.ends()
                .map_or(f64::NAN, |s| (s.lo() - c).max(c - s.hi()).max(0.0))
        };
        self.at
            .iter()
            .flatten()
            .map(|&(p, half)| {
                let g = [(raw.x, p.x), (raw.y, p.y), (raw.z, p.z)].map(|(s, c)| gap(s, mid(c)));
                let length = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                let near = length(g.map(|d| d / half)) < NODE_PAD_REACH;
                let share = if near {
                    NODE_PAD_SHARE_NEAR
                } else {
                    NODE_PAD_SHARE
                };
                NODE_PAD_SHARE_R3 * share * length(g)
            })
            .fold(radius, f64::min)
    }

    /// The range of the ordinary links whose padded boxes `padded` the
    /// node ends' cubes do not absorb: a cube absorbs the links next to it
    /// whose padded box it holds, at least one link staying, so the chain
    /// reads an arc. The carrier there runs inside the cube, which the
    /// node's claim reads whole, and so does the solution set the box
    /// would have counted.
    fn kept(&self, padded: &[Box3]) -> (usize, usize) {
        let (mut from, mut to) = (0, padded.len());
        if let Some(cube) = self.cube(0) {
            while to - from > 1 && padded[from].contained_in(cube) {
                from += 1;
            }
        }
        if let Some(cube) = self.cube(1) {
            while to - from > 1 && padded[to - 1].contained_in(cube) {
                to -= 1;
            }
        }
        (from, to)
    }

    /// The ordinary `links`, each `raw` its hull, less those a cube
    /// absorbs at the rung `radius` ([`Self::kept`]).
    fn trim<L>(&self, links: Vec<L>, raw: impl Fn(&L) -> Box3, radius: f64) -> Vec<L> {
        let padded: Vec<Box3> = links
            .iter()
            .map(|l| raw(l).pad(self.pad(raw(l), radius)))
            .collect();
        let (from, to) = self.kept(&padded);
        links.into_iter().take(to).skip(from).collect()
    }

    /// The cover of the ordinary `links`, each with its clearance,
    /// between the node ends' cubes where `first` has them, each link's
    /// box padded by its pad: the links a cube absorbs ([`Self::kept`])
    /// are its own, the cube's link spanning theirs, and the cover's
    /// clearance is the least of the links that stay, the cube's claim
    /// being the node's.
    fn close<T: Real>(
        &self,
        first: &[Link<T>],
        links: Vec<(Link<T>, Option<Clearance>)>,
        stop: Option<CoverStop>,
        radius: f64,
    ) -> Cover<T> {
        let padded: Vec<Box3> = links
            .iter()
            .map(|(l, _)| l.raw.pad(self.pad(l.raw, radius)))
            .collect();
        let (from, to) = self.kept(&padded);
        let clearance = least_clearance(links[from..to].iter().map(|(_, c)| *c));
        let mut padded = padded[from..to].to_vec();
        let mut links: Vec<Link<T>> = links[from..to].iter().map(|(l, _)| *l).collect();
        let node = |k: usize, link: Option<&Link<T>>, span: Option<(f64, f64)>| {
            Some(Link {
                raw: self.cube(k)?,
                span: span?,
                ..*link?
            })
        };
        let start = first
            .first()
            .zip(links.first())
            .map(|(f, l)| (f.span.0, l.span.0));
        let end = first
            .last()
            .zip(links.last())
            .map(|(f, l)| (l.span.1, f.span.1));
        if let Some(start) = node(0, first.first(), start) {
            links.insert(0, start);
            padded.insert(0, start.raw);
        }
        if let Some(end) = node(1, first.last(), end) {
            links.push(end);
            padded.push(end.raw);
        }
        Cover {
            links,
            padded,
            clearance,
            stop,
        }
    }
}

/// The least [`Clearance`] over a cover's links ([`Clearance::least`]);
/// `None` where a link's enclosure is refused or there is no link.
fn least_clearance(reads: impl Iterator<Item = Option<Clearance>>) -> Option<Clearance> {
    reads
        .map(|c| c.ok_or(()))
        .try_fold(None, |least: Option<Clearance>, c| {
            c.map(|c| Some(least.map_or(c, |l| l.least(c))))
        })
        .ok()
        .flatten()
}

/// One rung of either arm's probe: the tube it records, the chain's
/// least [`Clearance`] (dimensionless, the `sin θ` scale), its box
/// count, and, where the clearance is positive, what the one-arc proof
/// found. `one_arc` is `None` where the chain is no graph, so the proof
/// had no hypothesis; it never reads as proved where nothing was. The
/// clearance is `None` where a box's transversality enclosure was
/// refused ([`Rung::unmeasured`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rung {
    pub(crate) tube: SsiTube,
    pub(crate) clearance: Option<Clearance>,
    pub(crate) boxes: u32,
    pub(crate) one_arc: Option<Result<(), Shortfall>>,
    /// Why the rung's cover stopped halving, where it is no graph on
    /// the ℝ³ arm ([`CoverStop`]); `None` on the chart arms, whose
    /// chains are not halved.
    pub(crate) stop: Option<CoverStop>,
    /// Whether the chain was read no further than what refuses the rung
    /// ([`ChainRead::ToRefusal`]): it proves nothing and reports nothing.
    pub(crate) cut_short: bool,
    /// On the chart arm, the window whose own piece the one-arc proof
    /// refused ([`super::one_arc::NotOneArc`]).
    pub(crate) refused_window: Option<ChartWindow>,
}

impl Rung {
    /// Whether the rung's chain is a graph (a zero-free margin) proved
    /// one arc: the structure a rung is taken on ([`Rung::certifies`],
    /// [`narrowest_proving`]).
    fn proved(&self) -> bool {
        is_graph(self.clearance) && matches!(self.one_arc, Some(Ok(())))
    }

    /// The rung taken as limb 3's tube ([`limb_three`]): `None` where it
    /// is not [`Rung::proved`], else its margin decided once at the band
    /// ([`tube_transversality`]).
    ///
    /// # Errors
    ///
    /// As [`tube_transversality`], for a proved rung whose margin the
    /// band refuses.
    fn certifies<T: Decide>(&self, extent: T, band: Band) -> Result<Option<f64>, SsiError> {
        match self.clearance.filter(|_| self.proved()) {
            Some(clearance) => {
                tube_transversality(clearance, extent, (self.boxes, None), band).map(Some)
            }
            None => Ok(None),
        }
    }

    /// This rung over one stretch of a carrier and `next` over the stretch
    /// after it, at one radius, as a rung over both ([`one_rung`]).
    fn with(self, next: Self) -> Self {
        let clearance = self.clearance.zip(next.clearance).map(|(a, b)| a.least(b));
        Self {
            tube: self.tube,
            clearance,
            boxes: self.boxes + next.boxes,
            one_arc: match self.one_arc {
                Some(Ok(())) => next.one_arc,
                refused => refused,
            },
            stop: self.stop.or(next.stop),
            cut_short: self.cut_short || next.cut_short,
            refused_window: self.refused_window.or(next.refused_window),
        }
    }

    /// A chart rung recorded between the carrier's node ends `ends`.
    fn between_nodes(mut self, ends: NodeHalves) -> Self {
        if let SsiTube::Chart { nodes, .. } = &mut self.tube {
            *nodes = ends;
        }
        self
    }

    /// A rung at which a box's transversality enclosure was refused
    /// ([`tube_margin`]): it measured nothing, so it has no margin and
    /// no proof, and [`limb_three`] counts it rather than reading it.
    fn unmeasured(tube: SsiTube) -> Self {
        Self {
            tube,
            clearance: None,
            boxes: 0,
            one_arc: None,
            stop: None,
            cut_short: false,
            refused_window: None,
        }
    }

    /// A rung refused before its chain was read whole.
    fn cut_short(tube: SsiTube) -> Self {
        Self {
            cut_short: true,
            ..Self::unmeasured(tube)
        }
    }
}

/// **One padded chain box's graph margin** for an analytic pair: the
/// zero-free reading ([`tube_margin`]) of limb 3's graph quantity over
/// `bx` ([`graph_quantity`]); `None` where the enclosure is refused.
fn box_graph_margin<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    bx: Box3,
    e: Vec3<T>,
) -> Option<Clearance> {
    tube_margin(graph_quantity(s1, s2, bx, e))
}

/// **Enclosures of a carrier's two ends**, off the carrier's own
/// enclosure (`enclosed`), so each holds the end the carrier has and not
/// its rounding.
fn enclosed_ends<T: CertifiedBounds>(enclosed: &Curve3<Interval>, params: (T, T)) -> [Box3; 2] {
    let params = geom_core::scalar_map::Reads::read_brackets(&params);
    crate::carrier_net::carrier_span(enclosed, params)
        .ends
        .map(|end| Box3::point_of(end.on(enclosed)))
}

/// [`enclosed_ends`] of a net already enclosed, over its whole domain.
fn enclosed_ends_of(net: &NurbsCurve3<Interval>) -> [Box3; 2] {
    let (t0, t1) = net.domain();
    [t0, t1].map(|t| Box3::point_of(net.eval(Interval::from_bounds(t, t))))
}

/// How many steps of a carrier's domain its frame is looked for over
/// ([`SeatedPair::of`]), its ends among them.
// work-bound: unspendable — a fixed grid: which frame the boxes lie in turns on it, and any
// orthonormal one is sound
const SEAT_STEPS: u32 = 16;

/// **An analytic pair and its carrier in a frame of their own**
/// ([`super::enclose::Seat`]), enclosed: what limb 3 boxes for an edge at rest
/// where boxes along the world's axes do not prove it.
///
/// Where two surfaces cross at a small angle the graph quantity is that
/// angle's sine, and a box widens it by the surfaces' bend over the box. A
/// box along the section and across it is narrow against the bend; one askew
/// is not, so read along the world's axes alone such a section certifies at
/// some turns of the pair and at others not.
///
/// **The frame** is a function of the pair and the carrier: at the place of
/// the carrier, of [`SEAT_STEPS`]` + 1` evenly over its domain, where the two
/// gradients are nearest parallel, the first of equals, its axes are the
/// carrier's tangent and the two gradients' common line, each up to its
/// sense. That is where the reading has least to spare, and a rigid map
/// carries the place and both directions with the pair.
///
/// **What it does not promise.** The frame is one for the whole carrier, so
/// where the section turns away from it the boxes lie askew again. Two places
/// nearly as parallel as each other can change ranks by a rounding from one
/// pose to the next, and the pair is then read in the one frame or the other.
/// Any frame is sound: the axes are enclosures of one orthonormal frame, and
/// their rounding is in every box. But that a section certifies at every turn
/// is measured and not proved: at a tolerance of 1e-9, down to 0.0031 rad for
/// one that is near tangent at one end, and to 0.02 rad for one that is so at
/// both.
struct SeatedPair {
    net: NurbsCurve3<Interval>,
    pair: [Surface<Interval>; 2],
}

impl SeatedPair {
    /// The frame's pair; `None` where no place reads a direction (a
    /// degenerate carrier, a gradient refused at every place), or an operand
    /// has no frame: the world's axes serve.
    // bounds: rung3 — M6-2, the SSI rung-3 certificate: the frame is a choice, sound whichever it is
    fn of<T: Decide + Bounds + CertifiedEnclosure>(
        net: &NurbsCurve3<T>,
        (s1, s2): (&Surface<T>, &Surface<T>),
    ) -> Option<Self> {
        use geom_core::scalar_map::Reads;
        let net = net.read_brackets();
        let pair = [s1, s2].map(Reads::read_brackets);
        let middle = |[x, y, z]: [Interval; 3]| {
            let at = |i: Interval| i.middle().unwrap_or(f64::NAN);
            Vec3::new(at(x), at(y), at(z))
        };
        let (from, to) = net.domain();
        let mut least: Option<(f64, [Vec3<f64>; 3])> = None;
        for k in 0..=SEAT_STEPS {
            let t = from + (to - from) * (f64::from(k) / f64::from(SEAT_STEPS));
            let t = Interval::from_bounds(t, t);
            let p = net.eval(t);
            let [g1, g2] = pair.each_ref().map(|s| {
                let at = Box3::point_of(p);
                middle(super::enclose::implicit_gradient_enclosure(s, at)).normalize()
            });
            let d = net.deriv(t);
            let along = middle([d.x, d.y, d.z]).normalize();
            let sine = g1.cross(g2).norm();
            // A place whose directions do not read has a NaN among them.
            let reads = (sine + along.norm()).is_finite();
            if reads && least.is_none_or(|(s, _)| sine < s) {
                let normal = if g1.dot(g2) < 0.0 { g1 - g2 } else { g1 + g2 };
                least = Some((sine, [middle([p.x, p.y, p.z]), normal, along]));
            }
        }
        let (_, [at, normal, along]) = least?;
        let seat = super::enclose::Seat::along(geom_core::Point3::origin() + at, normal, along);
        let pair = {
            let [a, b] = pair;
            [
                super::pose::seated(&a, &seat)?,
                super::pose::seated(&b, &seat)?,
            ]
        };
        let net = net.map_points(|p| geom_core::Point3::from_array(seat.point(p.to_array())));
        Some(Self { net, pair })
    }
}

/// **Limb 3 of an analytic pair**: the ladder over [`probe_tube_analytic`],
/// between the node cubes read once ([`cube_ends`]). `searched` and `ends` are in
/// the frame `net` and the pair are.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: limb 3's ladder, over whichever frame it is handed
fn spatial_tube<S: Decide + Bounds + CertifiedEnclosure, T: Decide>(
    net: &NurbsCurve3<S>,
    pair: (&Surface<S>, &Surface<S>),
    (searched, ends): (Option<Box3>, [Box3; 2]),
    (widest, extent): (f64, T),
    band: Band,
) -> Result<(Rung, f64), SsiError> {
    let base = CoverBase::of(net);
    let nodes = cube_ends(&base, pair, (band, widest));
    limb_three((widest, extent), band, |radius| {
        Ok(
            probe_tube_analytic(&base, pair, (radius, nodes), (searched, ends, band.zero()))
                .map(|(rung, _)| rung),
        )
    })
}

/// Limb 3's **enclosure probe** for an analytic pair: the graph
/// criterion in ℝ³ over the carrier's cover at the given radius
/// ([`CoverBase::at`]), each box padded by it (or less beside a node),
/// and, where the margin is zero-free, the one-arc proof over the chain
/// cut to `searched` where a search clips to one ([`one_arc_r3`]), spanning
/// the carrier between its `ends`.
///
/// Pure enclosure arithmetic — **no trilean here**. Choosing the tube's
/// radius is cache *structure* (C6's f64 selection lane), and mixing
/// the ladder's rejected rungs into the K-funnel would both pollute the
/// telemetry and blur the one decision that matters. The single named
/// decision runs once, upstairs, on the chosen radius.
///
/// The cover is what the rung was read over. `None` when the chain is empty
/// or broken, a definite structural refusal; [`Rung::unmeasured`] where a
/// box's transversality enclosure is.
// bounds: rung3 — M6-2, the SSI rung-3 certificate
fn probe_tube_analytic<T: Decide + Bounds + CertifiedEnclosure>(
    base: &CoverBase<'_, T>,
    (s1, s2): (&Surface<T>, &Surface<T>),
    (radius, cube_ends): (f64, [CubeEnd; 2]),
    (searched, ends, eps): (Option<Box3>, [Box3; 2], f64),
) -> Option<(Rung, Cover<T>)> {
    let nodes = cube_ends.map(CubeEnd::half);
    let tube = SsiTube::Spatial {
        radius,
        narrow: None,
        nodes,
    };
    let cover = base.at((s1, s2), radius, nodes);
    let padded = &cover.padded;
    // The chain must actually be a chain: consecutive boxes share the
    // span endpoint the carrier passes through, so a definite separation
    // means the cover is not connected and the concatenation argument
    // does not hold.
    if padded.windows(2).any(|w| w[0].definitely_disjoint(w[1])) {
        return None;
    }
    let (first, last) = (cover.links.first()?, cover.links.last()?);
    let Some(worst) = cover.clearance else {
        return Some((Rung::unmeasured(tube), cover));
    };
    let axis = |e: &Vec3<T>| dominant_axis([e.x, e.y, e.z].map(|c| c.middle().unwrap_or(f64::NAN)));
    let end = |k: usize, at: Box3, e: &Vec3<T>| match nodes[k] {
        Some(_) => ChainEnd::Node,
        None => ChainEnd::At(at, axis(e)),
    };
    let unclaimed = (0..2).find_map(|k| match cube_ends[k] {
        CubeEnd::Unclaimed(node, half) => Some(Shortfall::NodeUnclaimed {
            end: u32::from(k == 1),
            half,
            node,
        }),
        _ => None,
    });
    let one_arc = worst.clear().map(|_| {
        if let Some(unclaimed) = unclaimed {
            return Err(unclaimed);
        }
        one_arc_r3(
            s1,
            s2,
            (padded, searched),
            [end(0, ends[0], &first.e), end(1, ends[1], &last.e)],
            eps,
        )
    });
    #[allow(clippy::cast_possible_truncation)]
    let rung = Rung {
        tube,
        clearance: Some(worst),
        boxes: padded.len() as u32,
        one_arc,
        stop: cover.stop,
        cut_short: false,
        refused_window: None,
    };
    Some((rung, cover))
}

/// One window of a pcurve's chart chain: in limb 3's tube
/// ([`chart_tube`]) one run of spans, the run's hull padded per axis,
/// and the run's parameter midpoint, where the probe reads the pcurve's
/// tangent; or, at an end that is a node, the box about the node its own
/// reading holds. In the two-chart chain ([`span_windows`]) one span,
/// padded, its midpoint unread and never a node: that chain hulls its
/// own runs ([`pair_tube_chain`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ChartWindow {
    /// The padded window, in chart units.
    pub(crate) rect: UvRect,
    /// The run's (or the span's) hull, unpadded: it holds the pcurve
    /// over `ends`.
    pub(crate) hull: UvRect,
    /// The run's (or the span's) parameter midpoint.
    pub(crate) mid: f64,
    /// The run's (or the span's) parameter ends.
    pub(crate) ends: (f64, f64),
    /// Whether it is a node's box (C2's node end): limb 3's claim over
    /// it is the node's own reading, not the transverse enclosure.
    pub(crate) node: bool,
}

/// The share of its distance from a node a window's pad is, at most
/// (D9, a fixed rule): limb 3's transverse enclosure near a node is
/// about the Hessian times the window's distance from it, and its
/// spread about the Hessian times the window's width with its pads, so
/// a pad that narrows in proportion to the distance keeps the spread a
/// share of the value at every scale (C2's node end).
pub(crate) const NODE_PAD_SHARE: f64 = 1.0 / 4.0;

/// The share of its distance from a node a window's pad is, at most,
/// within [`NODE_PAD_REACH`] of the node box's half-widths (D9): there
/// the window before the node's box must see the node across an angle
/// inside one sector between its rays (C5), which half the share past
/// it does not leave room for.
pub(crate) const NODE_PAD_SHARE_NEAR: f64 = 1.0 / 8.0;

/// The share of the chart chain's pad near a node ([`NODE_PAD_SHARE`],
/// [`NODE_PAD_SHARE_NEAR`]) an ℝ³ chain's box takes there (D9). A
/// measurement, not a derivation, and a matter of the debug coverage's
/// cost alone: with the coverage's cells budgeted by the tube's boxes
/// (`COVERAGE_CELLS_PER_BOX` in `pair_section::ruling`), every pose of
/// `a_nodes_arcs_are_carried_to_the_apex` and of the oblique sphere near
/// the critical tilt at ε `1e-12` carries, and its coverage closes, at a
/// share of one, a half and a quarter alike. Wider pads leave the sweep's
/// meetings beside the apex in more boxes at once, so the coverage reads
/// them in more cells: the oblique wall's closes in 263 596 cells at the
/// chart's share and 99 346 at a quarter, the oblique sphere's in 217 712
/// and 664. No pose read certifies at one share and not another.
pub(crate) const NODE_PAD_SHARE_R3: f64 = 1.0 / 4.0;

/// How many of its box's half-widths from a node the pad narrows at
/// [`NODE_PAD_SHARE_NEAR`] (D9); past it, at [`NODE_PAD_SHARE`], so the
/// tube the accounting banks outside the node's own region stays as
/// wide as the transverse enclosure allows. One half-width reaches the
/// window before the node's box, whose hull runs into the box: none at
/// all leaves the 78° node's last box across two sectors, and sixteen
/// narrow a lemniscate a hundredth of a unit across past its
/// accounting's cells.
pub(crate) const NODE_PAD_REACH: f64 = 1.0;

/// How many times the settled samples' reach from a node its box is,
/// half-width (D9; [`super::node::node_box`]): a march's last settled
/// sample stands within that reach, so the arc's last span, and the
/// hull of its control points, lie in the box with room, and the window
/// before it overlaps the box about their shared knot.
pub(crate) const NODE_BOX_REACH: f64 = 2.0;

/// How many of its own pads a run of spans' hull may extend along each
/// chart axis ([`chart_tube`]): a run grows while its hull stays within
/// this many pads, each axis against its own pad, so a window of several
/// spans is at most `RUN_EXTENT_PADS + 2` pads across and its pad stays
/// the one [`NODE_PAD_SHARE`] grades for the run's own hull. One: the
/// tube's reach sideways from the pcurve is then at most two pads, where
/// a window per span on a fine image holds it to one.
pub(crate) const RUN_EXTENT_PADS: f64 = 1.0;

/// **The chart tube's windows** (C2), laid as `layout` says:
///
/// - [`ChartLayout::Runs`]: **one padded rectangle per run of
///   consecutive nonempty spans** of the pcurve, the run's hull widened
///   by `pad = (pad_u, pad_v)`, a run growing while its hull's extent
///   along each axis stays within [`RUN_EXTENT_PADS`] of that axis's own
///   graded pad (a span wider than its pad is a run alone);
/// - [`ChartLayout::Spans`]: one padded rectangle per nonempty span.
///
/// Limb 3's probe proves over exactly these, at the layout the
/// certificate records, and the accounting pass banks exactly these, so
/// the two read one region.
///
/// Per run or per span, deliberately — not one rectangle around the
/// whole pcurve: a bounding box of a curve that wanders across its
/// domain contains regions the curve never enters, and the accounting
/// pass would account for cells nobody proved anything about; a window
/// of several spans is at most three of its pads across. Runs first
/// because the one-arc proof walks every window's boundary, so its cost
/// grows with their count, and a pcurve refined to a fine band holds
/// many spans to a pad; spans where a run's window reaches farther
/// sideways than the proof allows ([`chart_ladder`]).
///
/// **Graded toward its node ends**:
///
/// - at an end that is a node, with the half-widths `nodes` records
///   ([`SsiTube::Chart`]), the end span's window is the box of those
///   half-widths about the pcurve's end, the node's ([`ChartWindow::node`]);
/// - every other window's pad along each axis is at most
///   [`NODE_PAD_SHARE`] of its run hull's distance from the nearest
///   node ([`NODE_PAD_SHARE_NEAR`] within [`NODE_PAD_REACH`] of the
///   node box's half-widths), read in metres through the pads' own
///   ratio (each pad is the rung over that axis's chart speed), so the
///   tube's radius narrows box by box toward the node.
///
/// `None` when any span's hull is refused: a refused hull is NaI, and
/// its NaN endpoints are no window. No span of such a pcurve is
/// bounded, so the probe has nothing to prove over and the accounting
/// pass banks nothing — the stricter answer for both. The window hull
/// maps any refusal to NaI, so `!is_certified()` and `Real::is_poison`
/// agree on it today; the check asks `is_certified` because that is the
/// question that stays right if the hull ever hands a refusal on with
/// real endpoints. `None` too where the pcurve's end at a node does not
/// read, or where a node end leaves no window beside its box: a chain of
/// one window ending at a node holds no arc the tube reads.
pub(crate) fn chart_tube<T: geom_core::CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    pad: (f64, f64),
    nodes: NodeHalves,
    layout: ChartLayout,
) -> Option<Vec<ChartWindow>> {
    Some(Chain::of(pcurve, nodes).windows(pad, layout)?.1)
}

/// [`chart_tube`] over the pcurve's chain hulls `hulls`, which a ladder
/// reads once for all its rungs ([`Chain`]).
fn chart_tube_over<T: geom_core::CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    hulls: &[SpanHull],
    pad: (f64, f64),
    nodes: NodeHalves,
    layout: ChartLayout,
) -> Option<Vec<ChartWindow>> {
    let at = |end: usize| pcurve_end(pcurve, hulls, end);
    let mut centres = [None, None];
    for (e, slot) in centres.iter_mut().enumerate() {
        if nodes[e].is_some() {
            *slot = Some(at(e)?);
        }
    }
    let graded = centres.iter().any(Option::is_some);
    if graded && hulls.len() < 2 {
        return None;
    }
    // The pad about a hull: each axis's pad times the share of the
    // hull's distance from the nearest node it may be there, in rungs
    // (each axis's gap over that axis's pad): [`NODE_PAD_SHARE_NEAR`]
    // within [`NODE_PAD_REACH`] of the node box's half-widths,
    // [`NODE_PAD_SHARE`] past it.
    let padded = |hull: UvRect| {
        let gap = |(lo, hi): (f64, f64), c: f64| (lo - c).max(c - hi).max(0.0);
        let share = centres
            .iter()
            .zip(nodes)
            .filter_map(|(c, h)| c.zip(h))
            .map(|((cu, cv), (hu, hv))| {
                let (gu, gv) = (gap(hull.u, cu), gap(hull.v, cv));
                let near = libm::hypot(gu / hu, gv / hv) < NODE_PAD_REACH;
                let k = if near {
                    NODE_PAD_SHARE_NEAR
                } else {
                    NODE_PAD_SHARE
                };
                k * libm::hypot(gu / pad.0, gv / pad.1)
            })
            .fold(1.0_f64, f64::min);
        (pad.0 * share, pad.1 * share)
    };
    let n = hulls.len();
    let node_at = |k: usize| match k {
        0 => centres[0].zip(nodes[0]),
        _ if k == n - 1 => centres[1].zip(nodes[1]),
        _ => None,
    };
    let mut out = Vec::with_capacity(n);
    let mut k = 0;
    while k < n {
        if let Some((c, h)) = node_at(k) {
            out.push(ChartWindow {
                rect: UvRect {
                    u: (c.0 - h.0, c.0 + h.0),
                    v: (c.1 - h.1, c.1 + h.1),
                },
                hull: hulls[k].hull,
                mid: hulls[k].mid,
                ends: hulls[k].ends,
                node: true,
            });
            k += 1;
            continue;
        }
        let (mut hull, mut ends) = (hulls[k].hull, hulls[k].ends);
        let mut pads = padded(hull);
        let mut m = k + 1;
        match layout {
            // One window per span: the span alone.
            ChartLayout::Spans => {}
            // A run grows while its hull stays within its own pad along
            // each axis, the pad graded for the grown hull; a span wider
            // than its pad is a run alone.
            ChartLayout::Runs => {
                while m < n && node_at(m).is_none() {
                    let grown = hull.join(hulls[m].hull);
                    let p = padded(grown);
                    if grown.u.1 - grown.u.0 > RUN_EXTENT_PADS * p.0
                        || grown.v.1 - grown.v.0 > RUN_EXTENT_PADS * p.1
                    {
                        break;
                    }
                    (hull, ends, pads) = (grown, (ends.0, hulls[m].ends.1), p);
                    m += 1;
                }
            }
        }
        out.push(ChartWindow {
            rect: hull.widened(pads),
            hull,
            mid: geom::mid_param(ends.0, ends.1),
            ends,
            node: false,
        });
        k = m;
    }
    Some(out)
}

/// One window per nonempty span of the pcurve, its hull widened by
/// `pad`: the two-chart chain's ([`pair_tube_chain`]), which hulls the
/// two pcurves' windows in runs of one length on their shared spans.
/// `None` where [`span_hulls`] refuses.
fn span_windows<T: geom_core::CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    pad: (f64, f64),
) -> Option<Vec<ChartWindow>> {
    Some(
        span_hulls(pcurve)?
            .1
            .into_iter()
            .map(|SpanHull { hull, mid, ends }| ChartWindow {
                rect: hull.widened(pad),
                hull,
                mid,
                ends,
                node: false,
            })
            .collect(),
    )
}

/// One nonempty span of a pcurve: its hull, its parameter midpoint and
/// its parameter ends ([`span_hulls`]).
#[derive(Clone, Copy, Debug)]
struct SpanHull {
    hull: UvRect,
    mid: f64,
    ends: (f64, f64),
}

/// The half-widths of the node box at each end of a chart chain, start
/// first, `None` at an end that is not a node ([`SsiTube::Chart`]).
pub(crate) type NodeHalves = [Option<(f64, f64)>; 2];

/// **A pcurve's homogeneous channels**, which a part of a span is
/// restricted from ([`Self::part`]): `w·u`, `w·v` and the weights `w`.
struct ChartRows {
    channels: [Vec<Interval>; 2],
    weights: Vec<Interval>,
}

impl ChartRows {
    fn of<T: geom_core::CertifiedBounds>(pcurve: &NurbsCurve2<T>) -> Self {
        let weights: Vec<Interval> = pcurve
            .held_weights()
            .iter()
            .map(|&w| Interval::from_certified(w))
            .collect();
        let coords = pcurve.certified_coords();
        let channels = [0, 1].map(|k: usize| {
            (coords[k].iter().zip(&weights))
                .map(|(&c, &w)| c * w)
                .collect()
        });
        Self { channels, weights }
    }

    /// The control hull of the pcurve over `[a, b]` in its span `index`: its
    /// Bézier points there. `None` where a row does not read.
    fn part(&self, kv: &KnotVector, index: usize, (a, b): (f64, f64)) -> Option<UvRect> {
        let row = |channel: &[Interval]| {
            kv.with_coeffs(channel)?
                .span(index)?
                .restrict((Interval::from_certified(a), Interval::from_certified(b)))
                .ok()
        };
        let w = row(&self.weights)?;
        let hull = |channel: &[Interval]| least_and_greatest(&dehomogenize(&row(channel)?, &w)?);
        Some(UvRect {
            u: hull(&self.channels[0])?,
            v: hull(&self.channels[1])?,
        })
    }
}

/// Each nonempty span of the pcurve ([`SpanHull`]), in the hull of its own
/// Bézier points: the hull of its window's control points takes in the spans
/// beside it, a quintic's two on each side, and a span whose points do not
/// read has that one. `None` when any span's hull is refused ([`chart_tube`],
/// [`span_windows`]).
fn span_hulls<T: geom_core::CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
) -> Option<(&KnotVector, Vec<SpanHull>)> {
    let kv = pcurve.knots_f64_interim();
    let coords = pcurve.certified_coords();
    // One pair per chart channel, minted once: the coordinates and the
    // knots are both the pcurve's, so the count is `NurbsCurve2::new`'s
    // fact and the refusal arm is unreachable by construction.
    let (cu, cv) = kv.with_coeffs(&coords[0]).zip(kv.with_coeffs(&coords[1]))?;
    let rows = ChartRows::of(pcurve);
    let mut out = Vec::new();
    for index in kv.first_span()..=kv.last_span() {
        // Emptiness check and window construction are one step; both
        // channels share the vector, so both refuse the same indices.
        let (Some(wu), Some(wv)) = (cu.span(index), cv.span(index)) else {
            continue;
        };
        let (hu, hv) = (wu.hull(), wv.hull());
        let (u, v) = (hu.ends()?.pair(), hv.ends()?.pair());
        let (a, b) = (kv.knots()[index], kv.knots()[index + 1]);
        out.push(SpanHull {
            hull: rows.part(kv, index, (a, b)).unwrap_or(UvRect { u, v }),
            mid: geom::mid_param(a, b),
            ends: (a, b),
        });
    }
    Some((kv, out))
}

/// The most halvings a chain takes about one node end ([`chain_hulls`]):
/// a few for each of the twenty or so times an end span is halved to
/// reach a box at the finest band the kernel runs, with room.
///
/// A rung that spends them is not read, and the tube's next rung is the one
/// that a branch then stores.
// work-bound: construction — the tube's next rung is the one that a branch stores
const NODE_END_HALVINGS: usize = 128;

/// `span`'s two halves at its parameter's midpoint, the one nearer the
/// pcurve's end `end` first: each the control hull of the pcurve over
/// it, its span's rows restricted to it, so the curve is not touched.
/// `None` where the midpoint is not strictly inside it or a row does not
/// read.
fn halved_toward<T: geom_core::CertifiedBounds>(
    (pcurve, kv): (&NurbsCurve2<T>, &KnotVector),
    span: &SpanHull,
    end: usize,
) -> Option<[SpanHull; 2]> {
    let (lo, hi) = span.ends;
    let mid = geom::mid_param(lo, hi);
    if !(lo < mid && mid < hi) {
        return None;
    }
    let index = (kv.first_span()..=kv.last_span())
        .find(|&i| kv.knots()[i] <= lo && hi <= kv.knots()[i + 1])?;
    let rows = ChartRows::of(pcurve);
    let part = |ends: (f64, f64)| -> Option<SpanHull> {
        Some(SpanHull {
            hull: rows.part(kv, index, ends)?,
            mid: geom::mid_param(ends.0, ends.1),
            ends,
        })
    };
    let (low, high) = (part((lo, mid))?, part((mid, hi))?);
    Some(if end == 0 { [low, high] } else { [high, low] })
}

/// The least lower bound and the greatest upper one of `parts`, `None`
/// where one of them is not certified.
fn least_and_greatest(parts: &[Interval]) -> Option<(f64, f64)> {
    let mut ends = (f64::INFINITY, f64::NEG_INFINITY);
    for c in parts {
        let c = c.ends()?;
        ends = (ends.0.min(c.lo()), ends.1.max(c.hi()));
    }
    Some(ends)
}

/// Whether the box of half-widths `half` about `at` holds `hull`
/// strictly.
fn node_holds(hull: UvRect, at: (f64, f64), half: (f64, f64)) -> bool {
    let holds = |(lo, hi): (f64, f64), c: f64, h: f64| c - h < lo && hi < c + h;
    holds(hull.u, at.0, half.0) && holds(hull.v, at.1, half.1)
}

/// The most a span of a chain may be as long as, as a share of its
/// parameter distance from a node its chain ends at ([`chain_hulls`]).
/// The surfaces' angle there is to first order that distance times a
/// constant, so over a span no longer than half of it the angle varies
/// by less than its least, and an enclosure exact to first order holds
/// it off zero.
const NODE_SPAN_SHARE: f64 = 0.5;

/// **The chain a chart tube is laid on**: the pcurve's spans
/// ([`span_hulls`]), cut about each end that is a node whose box, of the
/// half-widths `nodes` records, does not hold the end span: that span is
/// halved toward the end until its last part lies strictly in the box,
/// and every other part is halved until it is at most
/// [`NODE_SPAN_SHARE`] as long as it is far from the end. A chain a march
/// laid ends inside its node's box, graded toward it, and is not cut. The
/// parts are the chain's spans, and the tube is proved over them as over
/// any other. A function of the pcurve and `nodes` alone, so every reader
/// of a certificate's tube lays the chain limb 3 proved. `None` where a
/// hull does not read, or no part lies in the box.
fn chain_hulls<T: geom_core::CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    nodes: NodeHalves,
) -> Option<Vec<SpanHull>> {
    let (kv, mut hulls) = span_hulls(pcurve)?;
    for (end, half) in nodes.into_iter().enumerate() {
        let Some(half) = half else { continue };
        let at = pcurve_end(pcurve, &hulls, end)?;
        let last = if end == 0 {
            hulls.first()?
        } else {
            hulls.last()?
        };
        if node_holds(last.hull, at, half) {
            continue;
        }
        // The spans still to be cut, the nearest the node last, and those
        // cut, from the node outward.
        if end == 0 {
            hulls.reverse();
        }
        let node = {
            let (lo, hi) = hulls.last()?.ends;
            if end == 0 { lo } else { hi }
        };
        let mut cut = Vec::with_capacity(hulls.len());
        let mut halvings = 0;
        while let Some(span) = hulls.pop() {
            let whole = if cut.is_empty() {
                node_holds(span.hull, at, half)
            } else {
                let (lo, hi) = span.ends;
                let far = (lo - node).abs().min((hi - node).abs());
                hi - lo <= NODE_SPAN_SHARE * far
            };
            if whole {
                cut.push(span);
                continue;
            }
            if halvings == NODE_END_HALVINGS {
                return None;
            }
            halvings += 1;
            let [near, far] = halved_toward((pcurve, kv), &span, end)?;
            hulls.extend([far, near]);
        }
        if end == 1 {
            cut.reverse();
        }
        hulls = cut;
    }
    Some(hulls)
}

/// **What every rung of a chart ladder lays its windows on**: a pcurve's
/// chain ([`chain_hulls`]), and whether the pcurve's tangent reads at each
/// of its span midpoints ([`chart_tangent`]). Both are the pcurve's and its
/// node ends' alone, whatever the rung's pad and layout, so a ladder reads
/// them once.
struct Chain<'a, T: geom_core::Real> {
    pcurve: &'a NurbsCurve2<T>,
    nodes: NodeHalves,
    /// `None` where [`chain_hulls`] lays no chain.
    spans: Option<Vec<SpanHull>>,
    /// Whether every midpoint's tangent is usable, read at the first rung
    /// that asks.
    tangents: OnceHere<bool>,
}

impl<'a, T: geom_core::CertifiedBounds> Chain<'a, T> {
    fn of(pcurve: &'a NurbsCurve2<T>, nodes: NodeHalves) -> Self {
        Self {
            pcurve,
            nodes,
            spans: chain_hulls(pcurve, nodes),
            tangents: OnceHere::new(),
        }
    }

    /// The windows of a rung at `pad` ([`chart_tube`]), beside the spans
    /// they are laid on.
    fn windows(
        &self,
        pad: (f64, f64),
        layout: ChartLayout,
    ) -> Option<(&[SpanHull], Vec<ChartWindow>)> {
        let spans = self.spans.as_deref()?;
        let windows = chart_tube_over(self.pcurve, spans, pad, self.nodes, layout)?;
        Some((spans, windows))
    }
}

/// The pcurve's chart point at its start (`end` 0) or its end (`end`
/// 1), its enclosure's middle, its spans read once ([`span_hulls`]);
/// `None` where it does not read.
fn pcurve_end<T: geom_core::CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    spans: &[SpanHull],
    end: usize,
) -> Option<(f64, f64)> {
    let t = if end == 0 {
        spans.first()?.ends.0
    } else {
        spans.last()?.ends.1
    };
    let p = pcurve.span_at(t)?.eval_in_span_at(t);
    let (u, v) = (p.x.middle()?, p.y.middle()?);
    (u.is_finite() && v.is_finite()).then_some((u, v))
}

/// The pcurve's tangent at the place `t`, through the bracket's upper
/// end, and its norm; `None` where the norm is not positive and finite
/// or the direction is zero. The transverse chart direction is a
/// DIRECTION — structure — so it is selected through the bracket,
/// exactly as the tube ladder's radius is. `powi(2)`, never `t.x * t.x`.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the chart probe's tangent read, the direction e⊥ is turned from
fn chart_tangent<T: Decide + Bounds + CertifiedEnclosure>(
    pcurve: &NurbsCurve2<T>,
    t: f64,
) -> Option<(f64, f64, f64)> {
    let d = pcurve.deriv_at(t);
    let tn = (d.x.powi(2) + d.y.powi(2)).sqrt().ends()?.hi();
    let (tx, ty) = (d.x.ends()?.hi(), d.y.ends()?.hi());
    // A positive finite norm and a nonzero direction: a lane whose root
    // pads an exact `0` outward reads a zero tangent as a positive norm,
    // so the zero is asked of `(tx, ty)` too.
    (tn.is_finite() && tn > 0.0 && tx.abs().max(ty.abs()) > 0.0).then_some((tx, ty, tn))
}

/// The tangent a window's `e⊥` is turned from ([`chart_tangent`]): at
/// the window's parameter middle, or, where that reads unusable, at the
/// midpoint of the window's span nearest it. A run's middle depends on
/// the pad and can be a knot, where a one-sided derivative may stall
/// while every span midpoint reads; a span midpoint does not depend on
/// the pad, and the probe has read every one usable first. `None` only
/// where no span of the window reads, which the probe refuses by name
/// ([`SsiError::TubeDegenerate`]).
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the chart probe's tangent read for a window, at its middle or its nearest span midpoint
fn window_tangent<T: Decide + Bounds + CertifiedEnclosure>(
    pcurve: &NurbsCurve2<T>,
    spans: &[SpanHull],
    w: &ChartWindow,
) -> Option<(f64, f64, f64)> {
    chart_tangent(pcurve, w.mid).or_else(|| {
        spans
            .iter()
            .filter(|s| w.ends.0 <= s.ends.0 && s.ends.1 <= w.ends.1)
            .min_by(|a, b| (a.mid - w.mid).abs().total_cmp(&(b.mid - w.mid).abs()))
            .and_then(|s| chart_tangent(pcurve, s.mid))
    })
}

/// How much of a rung's chain limb 3 reads ([`climb_tube`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChainRead {
    /// Up to the first reading that refuses the rung, past which it
    /// proves nothing: an end of the carrier its window does not reach
    /// ([`refuses_an_end`]), read first as the cheapest, or a window whose
    /// margin holds zero. The rung is then passed by ([`Probed::PassedBy`]).
    ToRefusal,
    /// Every window: what a refusal reports.
    Whole,
}

/// Limb 3's enclosure probe for the **plane × NURBS** arm: the same
/// criterion in the NURBS chart, where the locus is
/// `φ(u,v) = n·(S(u,v) − p₀) = 0` and `∇φ = (n·S_u, n·S_v)`.
///
/// - A zero-free enclosure of the component of `∇φ` transverse to the
///   pcurve's own tangent makes the zero set a graph over each window.
/// - Where it does, [`one_arc`] decides whether the chain holds one arc
///   spanning the carrier between its `ends`, and nothing else.
///
/// The region is [`chart_tube`] at `pad`, the ladder's `rung`
/// over each axis's chart speed. A ladder, which probes one pcurve at many
/// rungs, asks [`probe_chain`] over the chain it holds.
///
/// The chain is read as far as `read` ([`ChainRead`]).
///
/// `Ok(None)` when no window can be probed at this pad; a smaller rung
/// may still answer.
///
/// Each window's transverse direction `e⊥` is the pcurve's tangent
/// turned a quarter, read at the window's parameter middle
/// ([`window_tangent`]). The criterion is sound for any fixed direction,
/// so where that point is read decides only how wide the margin is.
///
/// # Errors
///
/// [`SsiError::TubeDegenerate`] when a window's transverse stretch is
/// zero, or the pcurve's tangent at one of its span midpoints is zero
/// or not finite. Neither depends on the pad, so no smaller rung cures
/// it: every span's midpoint is read before any window.
// bounds: rung3 — M6-2, the SSI rung-3 certificate
fn probe_tube_chart<'p, T: Decide + Bounds + CertifiedEnclosure>(
    pcurve: &NurbsCurve2<T>,
    boxes: &NurbsBoxes<'_, T>,
    phi: impl Into<ChartPhi<'p>>,
    (rung, pad, nodes, layout): (f64, (f64, f64), NodeHalves, ChartLayout),
    held: ([Box3; 2], Band),
    read: ChainRead,
) -> Result<Option<Rung>, SsiError> {
    let chain = Chain::of(pcurve, nodes);
    probe_chain(&chain, boxes, phi.into(), (rung, pad, layout), held, read)
}

/// [`probe_tube_chart`] over the pcurve's `chain`, read once for the rungs
/// of a ladder.
// bounds: rung3 — M6-2, the SSI rung-3 certificate
fn probe_chain<T: Decide + Bounds + CertifiedEnclosure>(
    chain: &Chain<'_, T>,
    boxes: &NurbsBoxes<'_, T>,
    phi: ChartPhi<'_>,
    (rung, pad, layout): (f64, (f64, f64), ChartLayout),
    (ends, band): ([Box3; 2], Band),
    read: ChainRead,
) -> Result<Option<Rung>, SsiError> {
    #[cfg(test)]
    tests::CHART_PROBES.with(|n| n.set(n.get() + 1));
    let (pcurve, nodes) = (chain.pcurve, chain.nodes);
    let Some((spans, windows)) = chain.windows(pad, layout) else {
        return Ok(None);
    };
    // The span midpoints are the pcurve's alone, whatever the pad, so an
    // unusable tangent at one refuses at this rung rather than sending
    // the ladder down rungs that read the same tangent.
    let usable = || spans.iter().all(|s| chart_tangent(pcurve, s.mid).is_some());
    if !chain.tangents.get_or_init(usable) {
        return Err(SsiError::TubeDegenerate(
            super::TubeDegeneracy::PcurveTangentUnusable,
        ));
    }
    let tube = SsiTube::Chart {
        rung,
        pad_u: pad.0,
        pad_v: pad.1,
        nodes,
        layout,
    };
    let domain = boxes.domain();
    let across = |(tx, ty, tn): (f64, f64, f64)| (-ty / tn, tx / tn);
    if let (ChainRead::ToRefusal, [first, ..], [.., last]) = (read, &windows[..], &windows[..]) {
        let with = |w: &ChartWindow| Some((*w, across(window_tangent(pcurve, spans, w)?)));
        // An unusable tangent is the walk's below to refuse by name.
        if let (Some(first), Some(last)) = (with(first), with(last))
            && refuses_an_end(boxes, phi, (domain, band), pcurve, [&first, &last], ends)
        {
            return Ok(Some(Rung::cut_short(tube)));
        }
    }
    let mut worst: Option<Clearance> = None;
    let mut probed = Vec::with_capacity(windows.len());
    for w in windows {
        let ((u0, u1), (v0, v1)) = (w.rect.u, w.rect.v);
        // Every window holds a span, and every span midpoint read
        // usable above, so this reads; were it ever not to, the tangent
        // is the pcurve's whatever the pad, and the probe refuses by
        // name rather than skip the rung.
        let Some((tx, ty, tn)) = window_tangent(pcurve, spans, &w) else {
            return Err(SsiError::TubeDegenerate(
                super::TubeDegeneracy::PcurveTangentUnusable,
            ));
        };
        // A window that names no region has no stretch to read.
        let Some(rect) = UvWindow::new(u0, u1, v0, v1) else {
            return Ok(None);
        };
        // A node's box: its claim is the node's own reading, read once
        // for the carrier ([`node_ends`]), and `∇φ` vanishes in it.
        if w.node {
            probed.push((w, across((tx, ty, tn))));
            continue;
        }
        let margin = match chart_transverse_margin(boxes, phi, rect, (tx, ty, tn))? {
            ChartMargin::Unbounded => return Ok(None),
            ChartMargin::Refused => return Ok(Some(Rung::unmeasured(tube))),
            ChartMargin::Read(margin) => margin,
        };
        worst = Some(worst.map_or(margin, |w| w.least(margin)));
        if read == ChainRead::ToRefusal && margin.clear().is_none() {
            return Ok(Some(Rung::cut_short(tube)));
        }
        probed.push((w, across((tx, ty, tn))));
    }
    if probed.is_empty() {
        return Ok(None);
    }
    // A chain of node boxes alone makes no transverse claim, so nothing
    // in it bounds the clearance: each node's own reading holds it.
    let worst =
        worst.unwrap_or_else(|| Clearance::Clear(Interval::from_bounds(f64::MAX, f64::INFINITY)));
    let one = worst.clear().map(|_| {
        // An `Undecided` here stays unnamed: past the side arm it may come
        // from that arm's own in-band readings, which are indeterminate.
        one_arc(boxes, phi, (domain, band), pcurve, &probed, ends)
    });
    let refused_window = one.and_then(|o| o.err()?.window);
    #[allow(clippy::cast_possible_truncation)]
    Ok(Some(Rung {
        tube,
        clearance: Some(worst),
        boxes: probed.len() as u32,
        one_arc: one.map(|o| o.map_err(|e| e.shortfall)),
        stop: None,
        cut_short: false,
        refused_window,
    }))
}

/// The most boxes a two-chart tube's chain has: consecutive span windows
/// are hulled in runs to stay within it ([`pair_tube_chain`]). A structure
/// choice (C6's `f64` lane): the one-arc proof walks every box's eight
/// faces, so its cost grows with the count, and a box over several
/// spans proves the same theorem over a wider region.
// work-bound: unspendable — no loop: divides a chain into runs, and the boxes that the proof walks turn on it
pub(crate) const PAIR_TUBE_BOXES: usize = 16;

/// **The two-chart tube's chain**: each box the product of the two
/// pcurves' padded span windows ([`span_windows`]), consecutive
/// spans hulled in runs so the chain has at most [`PAIR_TUBE_BOXES`],
/// with the parameter midpoint of each run. Limb 3 proves over exactly
/// these and the section's accounting banks exactly these.
///
/// The runs are of equal length along the curve, each chart coordinate
/// measured against the windows' whole extent in it, and not of equal
/// count: spans stand close where the fit asks for them, so runs of a
/// count are long where it does not, and a loop's box over a long run
/// bends too far to be a graph but in a narrow tube. Against its own
/// extents a thin loop is a round one, and each run a sixteenth of it.
///
/// `None` when either pcurve has no windows or the two disagree on their
/// spans: both are fitted on the carrier's own parameter, so their spans
/// are one list.
pub(crate) fn pair_tube_chain<T: geom_core::CertifiedBounds>(
    pcurves: (&NurbsCurve2<T>, &NurbsCurve2<T>),
    pads: PairPads,
) -> Option<Vec<(super::four::Box4, f64)>> {
    Some(
        pair_tube_windows(pcurves, pads)?
            .into_iter()
            .map(|(x, (from, to))| (x, geom::mid_param(from, to)))
            .collect(),
    )
}

/// [`pair_tube_chain`]'s boxes, each with the parameter range of its run.
#[allow(clippy::type_complexity)] // (box, range)
pub(crate) fn pair_tube_windows<T: geom_core::CertifiedBounds>(
    (pa, pb): (&NurbsCurve2<T>, &NurbsCurve2<T>),
    (pad_a, pad_b): PairPads,
) -> Option<Vec<(super::four::Box4, (f64, f64))>> {
    let wa = span_windows(pa, pad_a)?;
    let wb = span_windows(pb, pad_b)?;
    if wa.len() != wb.len() || wa.is_empty() || wa.iter().zip(&wb).any(|(a, b)| a.ends != b.ends) {
        return None;
    }
    let spans: Vec<(super::four::Box4, (f64, f64))> = wa
        .iter()
        .zip(&wb)
        .map(|(a, b)| {
            let sides = [a.rect.u, a.rect.v, b.rect.u, b.rect.v];
            (super::four::Box4(sides), a.ends)
        })
        .collect();
    let run_of = runs_of_a_length(&spans);
    let mut chain: Vec<(super::four::Box4, (f64, f64))> = Vec::new();
    for (i, &(b, ends)) in spans.iter().enumerate() {
        match chain.last_mut() {
            Some((held, (_, end))) if i > 0 && run_of[i] == run_of[i - 1] => {
                for (h, s) in held.0.iter_mut().zip(b.0) {
                    *h = (h.0.min(s.0), h.1.max(s.1));
                }
                *end = ends.1;
            }
            _ => chain.push((b, ends)),
        }
    }
    Some(chain)
}

/// Each of `spans`' run, by its index along the curve, no more than
/// [`PAIR_TUBE_BOXES`] of them ([`pair_tube_chain`]): a run of its own
/// where there are no more spans than that.
fn runs_of_a_length(spans: &[(super::four::Box4, (f64, f64))]) -> Vec<usize> {
    if spans.len() <= PAIR_TUBE_BOXES {
        return (0..spans.len()).collect();
    }
    let extent: [f64; 4] = core::array::from_fn(|c| {
        let ends = spans.iter().map(|(b, _)| b.0[c]);
        let (lo, hi) = ends.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b)| {
            (lo.min(a), hi.max(b))
        });
        hi - lo
    });
    // How far along the curve each window's middle stands.
    let mut along = vec![0.0f64];
    for w in spans.windows(2) {
        let step: f64 = (0..4)
            .map(|c| {
                let mid = |(b, _): &(super::four::Box4, _)| geom::mid_param(b.0[c].0, b.0[c].1);
                (mid(&w[1]) - mid(&w[0])).abs() / extent[c]
            })
            .filter(|d| d.is_finite())
            .sum();
        along.push(along[along.len() - 1] + step);
    }
    let whole = along[along.len() - 1];
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    let run = |s: &f64| ((s / whole * PAIR_TUBE_BOXES as f64) as usize).min(PAIR_TUBE_BOXES - 1);
    along.iter().map(run).collect()
}

/// The two-chart tube's pads, each chart's `(u, v)` in its own units.
type PairPads = ((f64, f64), (f64, f64));

/// Limb 3's enclosure probe for the **NURBS × NURBS** arm: the graph
/// criterion in ℝ⁴ ([`super::four::graph_margin`]) over a chain of
/// boxes, each the product of the two pcurves' padded span windows
/// ([`span_windows`] on each, the spans shared because both
/// pcurves were fitted on the carrier's parameter), and, where it is
/// zero-free, the one-arc proof over the chain cut to the product of
/// the two knot rectangles ([`super::four::one_arc_pair`]).
///
/// `None` when either pcurve has no windows, the two disagree on their
/// spans, or a tangent is unusable: a definite structural refusal at
/// this rung. [`Rung::unmeasured`] where a box's margin is.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: its two-chart tube, at the same bound
fn probe_tube_pair<T: Decide + Bounds + CertifiedEnclosure>(
    (pa, pb): (&NurbsCurve2<T>, &NurbsCurve2<T>),
    (na, nb): (&super::ChartedNurbs<'_, T>, &super::ChartedNurbs<'_, T>),
    (rung, (pad_a, pad_b)): (f64, PairPads),
    band: Band,
) -> Option<Rung> {
    use super::four::{Box4, PairBoxes, dominant, end_reach, graph_margin, one_arc_pair};
    let (sa, sb) = (na.speeds(), nb.speeds());
    let speeds = [sa.u.get(), sa.v.get(), sb.u.get(), sb.v.get()];
    let pair = PairBoxes::new(na, nb, speeds);
    let chain = pair_tube_chain((pa, pb), (pad_a, pad_b))?;
    // The tangent is a DIRECTION — structure — selected through the
    // bracket's upper end as the chart lane's is: the graph margin is
    // certified for whatever direction it is handed, so the read only
    // steers which determinant is asked.
    let tangent = |t: T| -> Option<[f64; 4]> {
        let (da, db) = (pa.deriv(t), pb.deriv(t));
        let hi = |x: T| Some(x.ends()?.hi());
        super::four::scaled_unit([hi(da.x)?, hi(da.y)?, hi(db.x)?, hi(db.y)?], speeds)
    };
    let mut worst: Option<Clearance> = None;
    let mut boxes = Vec::with_capacity(chain.len());
    for (x, mid) in chain {
        // A chain box's midpoint steers which determinant is asked: a
        // point the chain chose, entered as the constant it is.
        // from_f64: owed(a-place-entered-through-from-f64-reads-as-a-constant-at-sym) — a place: a
        //   pair tube chain box's midpoint: a point the chain chose, steering which determinant the
        //   certified graph margin is asked for
        let e = tangent(T::from_f64(mid))?;
        // No row reaches this refusal: the ℝ⁴ Jacobian is refused only
        // from a non-finite chart net, whose speeds `ChartedNurbs::mint`
        // refuses before any tube exists. It shares `tube_margin` and
        // the refused rung with the ℝ³ probe, which a row does reach.
        let Some(m) = tube_margin(graph_margin(&pair, x, e)) else {
            return Some(Rung::unmeasured(SsiTube::TwoChart { rung, pad_a, pad_b }));
        };
        worst = Some(worst.map_or(m, |w| w.least(m)));
        boxes.push(x);
    }
    // The chain is never empty ([`pair_tube_chain`]).
    let worst = worst?;
    // An end's state is a point the one-arc proof looks for inside an
    // end box `ε/8` wide on each axis: on the `f64` lane the bracket is
    // the point, and on a wider one any point of it is as good a read.
    let state = |t: T| {
        let (p, q) = (pa.eval(t), pb.eval(t));
        [p.x, p.y, q.x, q.y].map(|x| x.middle().unwrap_or(f64::NAN))
    };
    // Each end's dominant axis is read off its tangent; an unusable one
    // refuses the rung, as one inside the chain does.
    let (t0, t1) = pa.knot_values().domain();
    let [Some(e0), Some(e1)] = [t0, t1].map(tangent) else {
        return None;
    };
    let one = worst.clear().map(|_| {
        let ends = [(t0, e0), (t1, e1)].map(|(t, raw)| {
            let e: [f64; 4] = core::array::from_fn(|k| raw[k] / speeds[k]);
            (state(t), dominant(&pair, e))
        });
        let domain = Box4::of_charts(na.surface(), nb.surface());
        let mut along = None;
        for (k, p) in [pa, pb].into_iter().enumerate() {
            let (u, v) = (2 * k, 2 * k + 1);
            let rect = UvRect {
                u: domain.0[u],
                v: domain.0[v],
            };
            let within = (
                end_reach(band.zero(), speeds[u]),
                end_reach(band.zero(), speeds[v]),
            );
            if super::four::along_side(p, rect, within) {
                along = u32::try_from(k).ok();
                break;
            }
        }
        one_arc_pair(&pair, (&boxes, domain, along), ends, band.zero())
    });
    #[allow(clippy::cast_possible_truncation)]
    Some(Rung {
        tube: SsiTube::TwoChart { rung, pad_a, pad_b },
        clearance: Some(worst),
        boxes: boxes.len() as u32,
        one_arc: one,
        stop: None,
        cut_short: false,
        refused_window: None,
    })
}

/// [`certify_branch`]'s routing boundary for a NURBS operand with no
/// traced pcurve — the first operand's, which never has one.
pub(crate) const NURBS_LIMBS_NEED_PCURVE: &str = "a NURBS operand's limbs need the traced pcurve \
     (the ℝ⁴ trace supplies it; the ℝ³ trace has none)";

/// [`certify_branch`]'s routing boundary for a closed-form carrier
/// between two analytic operands, whose tube is the ℝ³ box chain.
pub(crate) const BOX_CHAIN_NEEDS_SPLINE: &str = "the ℝ³ uniqueness tube of two analytic \
     operands is a chain of a spline carrier's control-net hulls, which a closed-form carrier \
     does not have";

/// [`certify_branch`]'s routing boundary for a NURBS operand whose
/// analytic partner has no form the chart tube reads
/// ([`super::residual::ImplicitForm::kind`]): a spindle.
pub(crate) const CHART_TUBE_NEEDS_FORM: &str = concat!(
    "the chart uniqueness tube reads ",
    implicit_partners!(),
    " against a NURBS surface; this partner has no form it reads"
);

/// [`certify_branch`]'s refusal of a chart's partner whose parameters are
/// not exact at the certificate's scalar: its canonical form is `f64`
/// structure, and a widened partner is a family of surfaces.
pub(crate) const CHART_TUBE_PARTNER_INEXACT: &str = "the chart uniqueness tube reads a \
     partner through its canonical form at f64, and this partner's parameters are not exact, \
     certified values at the certificate's scalar — refused rather than represented by a \
     midpoint";

/// **The form limb 3 reads a chart's partner by**: the partner, a plane
/// among them, at `f64` ([`super::residual::ImplicitForm`]), so only
/// where every scalar of it but its frame's directions is an exact `f64`
/// whose enclosure certifies. A scalar that left its domain is refused
/// with a widened one, however exact its endpoints: the form would be of
/// an equation nobody evaluated (S41).
///
/// The frame's axis and `u_ref` are read at their midpoints where their
/// certified enclosure is rounding-wide ([`frame_direction`], the reading
/// the ring composite takes): a frame lifted to an enclosure scalar from
/// an `f64` one encloses one rotation a few ulps wide. The form's `f64`
/// surface then stands on those midpoints, its structure, and the form
/// reads every value and gradient through the partner's own frame
/// enclosure ([`super::residual::ImplicitForm::with_frame`]): each
/// encloses the turned partner's, so the midpoint costs nothing a read
/// does not carry. A frame wider than rounding still refuses.
///
/// **What the midpoint surface is read for**: the partner's kind (which
/// form), its radii or slope (exact), and the `f64` residual the
/// boundary pass's settling reads: that pass re-poses the midpoint surface
/// about its crossing's anchor and reads [`crate::implicit_residual`] on
/// it, for a seed it then holds to a tolerance.
/// Limb 3's tube reads the form only through [`ChartPhi`] (`φ`, `∇f`,
/// its partials and sup) and the node box ([`super::node::node_box`]:
/// `φ`, its frame gradient, Hessian and vectors), every one of them
/// through the frame enclosure, so nothing the certificate rests on reads
/// the midpoint.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`]: [`CHART_TUBE_PARTNER_INEXACT`]
/// for a widened or domain-violated scalar, [`CHART_TUBE_NEEDS_FORM`] for
/// a partner with no form.
pub(crate) fn chart_partner_form<T: CertifiedEnclosure>(
    partner: &Surface<T>,
) -> Result<super::residual::ImplicitForm, SsiError> {
    let bracket = CertifiedEnclosure::certified_bracket;
    let inexact = || SsiError::UnsupportedCertificate {
        what: CHART_TUBE_PARTNER_INEXACT,
    };
    let no_form = || SsiError::UnsupportedCertificate {
        what: CHART_TUBE_NEEDS_FORM,
    };
    let Some(frame) = partner.frame() else {
        return Err(no_form());
    };
    let point = |x: T| bracket(x).and_then(Ends::point);
    let certified = |v: Vec3<T>| -> Option<[(f64, f64); 3]> {
        let [x, y, z] = v.to_array().map(&bracket);
        Some([x?.pair(), y?.pair(), z?.pair()])
    };
    let exact = |x: T| point(x).ok_or_else(inexact);
    let (Some(axis), Some(u_ref)) = (certified(frame.axis()), certified(frame.u_ref())) else {
        return Err(inexact());
    };
    let (Some((axis_mid, axis_turn)), Some((u_mid, u_turn))) =
        (frame_direction(axis), frame_direction(u_ref))
    else {
        return Err(inexact());
    };
    let o = frame.origin();
    let origin = geom_core::Point3::new(exact(o.x)?, exact(o.y)?, exact(o.z)?);
    let exact_frame = axis_turn == 0.0 && u_turn == 0.0;
    let mid = if exact_frame {
        // Exact throughout: the partner's frame at `f64`, its bits kept.
        // Its point value is read within its own kind (an `Exact`
        // scalar's brackets as `Interval`, then `point_value`), never
        // by a map across kinds, which reads no frame.
        if T::WITNESS == geom_core::Witness::Exact {
            geom_core::scalar_map::Reads::read_brackets_whole(&frame)
                .and_then(|read| read.point_value())
                .ok_or_else(inexact)?
        } else {
            geom_core::scalar_map::Reads::certified_points_at_a_point(&frame).ok_or_else(inexact)?
        }
    } else {
        // The midpoints of a frame's enclosures each within rounding of
        // the frame's own axis ([`frame_direction`]): square to
        // rounding, the seam squared about the axis.
        let axis = geom_core::UnitVec3::along(Vec3::new(axis_mid[0], axis_mid[1], axis_mid[2]));
        let u = Vec3::new(u_mid[0], u_mid[1], u_mid[2]);
        debug_assert!(
            geom_core::RigidMotion::square_to_rounding(axis, u),
            "a frame's midpoint seam is square to its midpoint axis"
        );
        geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            origin, axis, u,
        ))
    };
    let at_f64 = match *partner {
        Surface::Plane { .. } => Surface::Plane { frame: mid },
        Surface::Cylinder { radius, .. } => Surface::Cylinder {
            frame: mid,
            radius: radius
                .try_lifted(&geom_core::lift::CertifiedPoint)
                .ok_or_else(inexact)?,
        },
        Surface::Cone(cone) => Surface::Cone(
            cone.try_lifted(&geom_core::lift::CertifiedPoint, mid)
                .ok_or_else(inexact)?,
        ),
        Surface::Sphere { radius, .. } => Surface::Sphere {
            frame: mid,
            radius: radius
                .try_lifted(&geom_core::lift::CertifiedPoint)
                .ok_or_else(inexact)?,
        },
        Surface::Torus { ring, .. } => Surface::Torus {
            frame: mid,
            ring: ring
                .try_lifted(&geom_core::lift::CertifiedPoint)
                .ok_or_else(inexact)?,
        },
        _ => return Err(no_form()),
    };
    let form = super::residual::ImplicitForm::of(&at_f64).map_err(|_| no_form())?;
    if exact_frame {
        return Ok(form);
    }
    let enclose = |b: [(f64, f64); 3]| b.map(|(lo, hi)| Interval::from_bounds(lo, hi));
    let ([ax, ay, az], [ux, uy, uz]) = (enclose(axis), enclose(u_ref));
    let (e2, e0) = (Vec3::new(ax, ay, az), Vec3::new(ux, uy, uz));
    Ok(form.with_frame([e0, e2.cross(e0), e2]))
}

/// [`noded_chain`] with no node end.
#[cfg(test)]
pub(crate) fn tube_chain(
    carrier: &NurbsCurve3<f64>,
    pair: (&Surface<f64>, &Surface<f64>),
    radius: f64,
) -> Vec<ChainBox<f64>> {
    noded_chain(carrier, pair, (radius, [None, None]))
}

/// **The chain limb 3 proves a rung over, re-derived**: the carrier's
/// cover against `pair` at `radius` ([`CoverBase::at`]), each box padded
/// by its pad, beside the axis limb 3 read it a graph over the slices
/// square to and the carrier's parameter span it hulls; between the
/// node cubes of the half-widths `nodes` ([`SsiTube::Spatial`]), each
/// node end's box its cube, the boxes narrowing toward the node. The
/// cover is a function of the carrier, the pair, the rung and the
/// cubes, and limb 3's probe reads this one, so a reader holding a
/// certificate's rung holds the region it proved.
pub(crate) fn noded_chain(
    carrier: &NurbsCurve3<f64>,
    pair: (&Surface<f64>, &Surface<f64>),
    (radius, nodes): (f64, CubeHalves),
) -> Vec<ChainBox<f64>> {
    chain_of(CoverBase::of(carrier).at(pair, radius, nodes))
}

/// A cover's chain: each box as it was proved, its axis and its span.
fn chain_of(cover: Cover<f64>) -> Vec<ChainBox<f64>> {
    cover
        .links
        .into_iter()
        .zip(cover.padded)
        .map(|(l, b)| (b, l.e, l.span))
        .collect()
}

/// **A certificate's chain, or nothing**: [`noded_chain`] at `rung`
/// where it has the `boxes` the certificate counted there, `None` where
/// it has another number. Every reader of a tube's recorded rung takes its
/// chain through here: the accounting banks no box of a chain that is
/// not the one counted, and the carry desyncs. The narrow rung's chain is
/// handed on by its proof ([`narrow_rung`]).
pub(crate) fn counted_chain(
    carrier: &NurbsCurve3<f64>,
    pair: (&Surface<f64>, &Surface<f64>),
    (rung, boxes): (f64, u32),
    nodes: CubeHalves,
) -> Option<Vec<ChainBox<f64>>> {
    let chain = noded_chain(carrier, pair, (rung, nodes));
    (u32::try_from(chain.len()) == Ok(boxes)).then_some(chain)
}

/// The narrow chain a certificate's `narrow` rung derives, or `None` where
/// it has not the `boxes` counted: what a row reads the pad and the box
/// count of a carried branch against.
#[cfg(test)]
pub(crate) fn counted_narrow(
    carrier: &NurbsCurve3<f64>,
    pair: (&Surface<f64>, &Surface<f64>),
    narrow: NarrowRung,
    nodes: CubeHalves,
) -> Option<Vec<ChainBox<f64>>> {
    let base = CoverBase::of(carrier).shortened(nodes);
    let chain = chain_of(base.at(pair, narrow.rung, nodes));
    (u32::try_from(chain.len()) == Ok(narrow.boxes)).then_some(chain)
}

/// **The narrow rung of a search's branch, asked by its carry** (C2):
/// the narrowest rung of the ladder below the tube's whose own cover of
/// `carrier` is a graph and proved one arc, over the same box, between
/// the same ends and at the same ε as the tube was
/// ([`narrowest_proving`]), beside the very chain it was proved over.
/// `tube` is the certificate's rung and count, which is the answer where no
/// narrower rung proves, with no chain past the tube's own, and `nodes` its
/// node cubes, which every rung's chain ends at. Its first cover is the
/// tube's with the links shortened ([`CoverBase::shortened`]).
pub(crate) fn narrow_rung(
    carrier: &NurbsCurve3<f64>,
    (s1, s2): (&Surface<f64>, &Surface<f64>),
    (searched, extent, band): (Box3, f64, Band),
    tube: (f64, u32),
    nodes: CubeHalves,
) -> (NarrowRung, Option<Vec<ChainBox<f64>>>) {
    let enclosed = geom_core::scalar_map::Reads::read_brackets(carrier);
    let ends = enclosed_ends(
        &Curve3::Nurbs(std::sync::Arc::new(enclosed)),
        carrier.domain(),
    );
    let base = CoverBase::of(carrier).shortened(nodes);
    let proved = core::cell::Cell::new(None);
    let narrow = narrowest_proving((extent, band), tube, |radius| {
        let (rung, cover) = probe_tube_analytic(
            &base,
            (s1, s2),
            (radius, nodes.map(|h| h.map_or(CubeEnd::Arc, CubeEnd::Node))),
            (Some(searched), ends, band.zero()),
        )?;
        // The search ends at the first rung that proves.
        if rung.proved() {
            proved.set(Some(chain_of(cover)));
        }
        Some(rung)
    });
    (narrow, proved.into_inner())
}

/// The halvings [`wider_chain`] takes of the radii between a tube's rung
/// and the one above it: a tube within a hundredth of the rung of the
/// widest there is, where the radii that prove are the ones below some
/// radius. A branch whose tube no halving widens is accounted over the
/// certificate's.
// work-bound: construction — the certificate's own tube stands where no wider one proves
const WIDER_HALVINGS: u32 = 7;

/// **A wider tube than the certificate's**, for the accounting that spent
/// its cells over that one ([`super::accounted_r3`]). The ladder's rungs
/// halve ([`tube_ladder`]), so the widest tube a branch has may be near
/// twice the one it took, and the cells the accounting reads are most of
/// them just outside the tube, more of them the narrower it is. The radii
/// between are halved ([`WIDER_HALVINGS`]), and this is the chain at the
/// widest read whose cover is a graph and proved one arc, over `searched`,
/// between the ends and at the ε the tube was: the section in it is the
/// carrier's arc, as in the tube, so a cell inside one of its boxes is
/// accounted for. Its radius, with it; `None` where none read proves.
pub(crate) fn wider_chain(
    carrier: &NurbsCurve3<f64>,
    (s1, s2): (&Surface<f64>, &Surface<f64>),
    (searched, band): (Box3, Band),
    (radius, nodes): (f64, CubeHalves),
) -> Option<(f64, Vec<Box3>)> {
    let (t0, t1) = carrier.domain();
    let ends = [t0, t1].map(|t| {
        let p = carrier.eval(t);
        Box3::between(p, p)
    });
    let base = CoverBase::of(carrier);
    let cubes = nodes.map(|h| h.map_or(CubeEnd::Arc, CubeEnd::Node));
    let wide = widest_between(radius, |mid| {
        let at = (mid, cubes);
        probe_tube_analytic(&base, (s1, s2), at, (Some(searched), ends, band.zero()))
            .is_some_and(|(rung, _)| rung.proved())
    });
    (wide > radius).then(|| (wide, base.at((s1, s2), wide, nodes).padded))
}

/// The widest radius read that `proves`, of those between `radius`, which
/// does, and twice it ([`WIDER_HALVINGS`]).
fn widest_between(radius: f64, proves: impl Fn(f64) -> bool) -> f64 {
    let (mut held, mut refused) = (radius, 2.0 * radius);
    for _ in 0..WIDER_HALVINGS {
        let mid = 0.5 * (held + refused);
        if proves(mid) {
            held = mid;
        } else {
            refused = mid;
        }
    }
    held
}

/// Why limb 3 did not prove a tube's chain one arc, read at the
/// narrowest rung whose chain was a graph but not proved one arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OneArcRefusal {
    /// A box of the chain, cut to the wall's domain (and to a search's
    /// box searched where it clips to one), holds this many simple solutions on
    /// its boundary, certified, where one arc through it gives two. None:
    /// no arc runs through it. More: another arc of the locus lies in it,
    /// or the locus leaves the box's region and comes back inside it.
    Count {
        /// The certified count.
        solutions: u32,
    },
    /// Two consecutive boxes each hold one piece of the locus, and the
    /// reading that would show the pieces meet certifies no shared
    /// solution there.
    Unlinked,
    /// The chain's pieces stop short of an end of the carrier, certified:
    /// an arc's box holds no solution on the slice through that end and
    /// none within ε of it, or a side's stretch does not reach the end,
    /// or the boundary pass reads the side clear there. Read also where a
    /// box resolved no piece, when the end is certified unreached by its
    /// own box: no chain reaches it.
    Short,
    /// The carrier passes along a side of the wall's domain between two
    /// points where the partner crosses it, decided more than ε apart: one
    /// arc of the locus leaves the wall at the first and another enters at
    /// the second, both within ε of the side between them. The carrier is
    /// near the locus all along, and joins two arcs of it. It is so however
    /// short the carrier's spans are.
    JoinsArms,
    /// A walk of a box's boundary resolved no count, or a linking
    /// reading no sign. A solution on the boundary may be tangential to
    /// it, sit where faces of the box meet, or lie below the walk's
    /// resolution. The cause carries the escalation as the funnel
    /// recorded it. On the two-chart tube the two shapes below are
    /// renamed out of it, and on the chart tube the end's.
    Undecided(Indeterminate),
    /// The chart tube's boxes each hold one piece and link, and whether
    /// the arc reaches the carrier's `end` (`0` its start) resolved
    /// nothing: no solution is certified within ε of that end, nor
    /// certified absent there. The cause carries the escalation as the
    /// funnel recorded it.
    EndUndecided {
        /// Which end of the carrier.
        end: u32,
        /// The escalation.
        cause: Indeterminate,
    },
    /// The two-chart tube's walk resolved nothing, and the carrier's
    /// image on a chart lies along a side of that chart's domain (a
    /// boundary row or column) within the end box: the locus may run on
    /// a face of every box rather than cross it, where no root is
    /// isolated. The image is placed, not the locus.
    AlongSide {
        /// The chart: `0` the first operand's, `1` the second's.
        chart: u32,
    },
    /// The two-chart tube's walk resolved nothing at an end of the
    /// carrier, which lies on this many sides of the two charts' domains
    /// at once, each within the end box: its root may sit on an edge or
    /// corner where those sides meet, which no face's walk isolates.
    EndOnSides {
        /// How many domain sides the end lies on.
        sides: u32,
    },
    /// The chain ends at a node of the section, a cone's apex on the
    /// partner or a crossing tangency, and the node's reading claims no
    /// cube about the carrier's end there (C2's node end): at the apex,
    /// across every cube holding the chain's end span, the partner's
    /// gradient is not proved to keep the apex the pair's only tangency;
    /// at a crossing, the Krawczyk operator proves no tangency a node
    /// alone in such a cube, or reads the cube about the end at the seed
    /// reach undecided. The unit rows
    /// `an_end_at_the_apex_is_the_nodes_only_where_the_partner_holds_it`
    /// and `an_end_at_a_crossing_is_the_nodes_only_where_the_tangency_is_a_node`
    /// read it, against a plane touching the cone at its apex and a rod
    /// whose crossing stands off the cone within the band's escalation; no
    /// section row does. A section the count lists as noded at the apex has its
    /// partner's tangent plane cutting the cone in two rulings, where the
    /// claim holds on a narrow enough cube, and the carrier is graded to
    /// well inside the widest (`Fitted::graded`); in the poses read, a partner
    /// whose claim needs a cube narrower than that, near the critical tilt,
    /// holds a count's witness inside the widest cube first, which the march
    /// refuses (`SsiError::SeedInNode`) before any tube is read
    /// (`a_partner_near_the_critical_tilt_carries_or_refuses_its_seed_in_the_node`).
    NodeUnclaimed {
        /// Which end of the chain: `0` its start, `1` its end.
        end: u32,
        /// The half-width of the widest cube read about the carrier's
        /// end there, in metres; each narrower one read is half the last.
        half: f64,
        /// The node the end is at: a cone's apex, or a crossing tangency,
        /// whose cube's claim is the Krawczyk operator's on the pair's
        /// tangency system (`super::crossing`), or one that it could not
        /// say was there.
        node: CubeNode,
    },
}

impl core::fmt::Display for OneArcRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Count { solutions: 0 } => {
                "a box of the chain holds no boundary solution: no arc of the locus runs \
                 through it"
            }
            Self::Count { solutions } => {
                return write!(
                    f,
                    "a box of the chain holds {solutions} boundary solutions, not two: a \
                     second arc, or the locus leaving and re-entering the box's region"
                );
            }
            Self::Unlinked => {
                "two consecutive boxes each hold one piece, and no shared solution joins them"
            }
            Self::Short => {
                "the pieces stop short of an end of the carrier: no solution lies on the \
                 slice through that end or within the tolerance of it"
            }
            Self::JoinsArms => {
                "the carrier passes along a side of the wall between two points where the \
                 partner crosses it, farther apart than the tolerance: it joins two arcs of the \
                 intersection"
            }
            Self::Undecided(_) => {
                "a box's boundary walk resolved no count: a solution tangent to it, where \
                 its faces meet, or below the walk's resolution"
            }
            Self::EndUndecided { end, .. } => {
                let end = if *end == 0 { "start" } else { "end" };
                return write!(
                    f,
                    "the boxes hold one arc, and no reading resolves whether it comes within the \
                     tolerance of the carrier's {end}"
                );
            }
            Self::NodeUnclaimed { end, half, node } => {
                let end = if *end == 0 { "start" } else { "end" };
                let node = match node {
                    CubeNode::Apex => "a cone's apex on the partner",
                    CubeNode::Crossing => "a crossing tangency of the pair",
                    CubeNode::CrossingUnread => {
                        return write!(
                            f,
                            "whether the pair has a crossing tangency at the chain's {end} is not \
                             read, so no cube about it, up to {half:e} m across half, ends the tube"
                        );
                    }
                };
                return write!(
                    f,
                    "the chain's {end} is at {node}, and no cube about it up to {half:e} m \
                     across half is proved to hold it as the pair's only tangency, a node"
                );
            }
            Self::AlongSide { chart } => {
                return write!(
                    f,
                    "a box's boundary walk resolved no count, and the carrier lies along a \
                     boundary row of chart {chart}'s domain: the locus may run on a face of every \
                     box, where no root is isolated"
                );
            }
            Self::EndOnSides { sides } => {
                return write!(
                    f,
                    "the walk at an end of the carrier resolved nothing, and that end lies on \
                     {sides} domain sides at once, where no face's walk isolates its root"
                );
            }
        })
    }
}

/// **The chart arm's ladder, runs first** ([`ChartLayout`]): limb 3's
/// ladder ([`limb_three`]) over the chain laid as runs of spans, and
/// where that refuses with a refusal the layout can change
/// ([`layout_can_change`]), the whole ladder again over a window per
/// span, whose answer, proof or refusal, is the certificate's. A rung
/// that certifies records the layout that proved it
/// ([`probe_tube_chart`]).
///
/// A pose that refuses on both layouts pays for both ladders, so each
/// climb reads a rung where the last one failed first. Where the one-arc
/// proof refused a window's own piece, the window a later rung lays over
/// that stretch of the pcurve is laid by `windows` and read alone by
/// `refuses`; a rung whose window it refuses is not one arc, whatever its
/// others hold, and is passed by ([`climb_tube`]). Beside a node the pad is the
/// node's share of the distance until the rung is narrower, so the same
/// window comes back at rung after rung, and is not read again.
fn chart_ladder<T: Decide>(
    (widest, extent): (f64, T),
    band: Band,
    windows: impl Fn(f64, ChartLayout) -> Option<Vec<ChartWindow>>,
    refuses: impl Fn(&ChartWindow) -> bool,
    mut probe: impl FnMut(f64, ChartLayout, ChainRead) -> Result<Option<Rung>, SsiError>,
) -> Result<(Rung, f64), SsiError> {
    // The last window refused, across both layouts: its piece is a
    // reading of the window alone.
    let mut last: Option<ChartWindow> = None;
    let mut climbed = |layout| {
        climb_tube(
            (widest, extent),
            band,
            ChainRead::ToRefusal,
            |radius, read| {
                if let (ChainRead::ToRefusal, Some(refused)) = (read, last) {
                    let over = windows(radius, layout).and_then(|ws| {
                        ws.into_iter()
                            .find(|w| !w.node && w.ends.0 <= refused.mid && refused.mid <= w.ends.1)
                    });
                    let same = |w: &ChartWindow| w.rect == refused.rect && w.hull == refused.hull;
                    if let Some(w) = over.filter(|w| same(w) || refuses(w)) {
                        last = Some(ChartWindow {
                            mid: refused.mid,
                            ..w
                        });
                        return Ok(Probed::PassedBy);
                    }
                }
                let rung = probe(radius, layout, read)?;
                if let Some(w) = rung.and_then(|r| r.refused_window) {
                    last = Some(w);
                }
                Ok(Probed::of(rung))
            },
        )
    };
    match climbed(ChartLayout::Runs) {
        Err(e) if layout_can_change(&e) => {
            #[cfg(test)]
            tests::LADDER_FALLBACKS.with(|n| n.set(n.get() + 1));
            climbed(ChartLayout::Spans)
        }
        answered => answered,
    }
}

/// Whether a chart ladder's refusal can answer otherwise over another
/// layout of its chain ([`chart_ladder`]). Two cannot:
///
/// - [`SsiError::TubeLadderEmpty`]: every rung fell below the floor,
///   decided from the extent and the band before any chain is laid;
/// - [`super::TubeDegeneracy::PcurveTangentUnusable`]: read at every
///   span midpoint before any window ([`probe_tube_chart`]), so the same
///   for any layout.
///
/// Every other refusal reads the windows (their margins, their one-arc
/// walk, the clearance they leave), so a window per span may answer it.
fn layout_can_change(e: &SsiError) -> bool {
    !matches!(
        e,
        SsiError::TubeLadderEmpty { .. }
            | SsiError::TubeDegenerate(super::TubeDegeneracy::PcurveTangentUnusable)
    )
}

/// **A pose limb 3 proves only per span** (the chart arm's
/// [`ChartLayout`] rows): a rod of radius 2.4 mm lying 0.69 mm over the
/// flat unit wall `S(u, v) = (u, v, 0)` along the diagonal cuts it in two
/// lines 4.6 mm apart; the carrier and its pcurve are one of them, the
/// pcurve 100 spans each 0.1 mm along `u`. At an extent of 8 cm the
/// ladder's rungs run from 1 cm to its floor of 1.25 mm (eight band
/// zeros of 0.1 mm). A window reaching past the midline between the
/// two lines reads a transverse gradient that changes sign there, so
/// the rung refuses. An axis-aligned window about a diagonal reaches
/// `√2·pad` across it per span, and up to `(3/√2)·pad` about a run as
/// long as its pad: at the floor 1.77 mm per span, short of the
/// midline's 2.3 mm, and 2.65 mm per run, past it. So runs refuse at
/// every rung, and spans certify at the floor.
#[cfg(test)]
pub(crate) struct SpansOnly {
    /// The rod.
    pub(crate) rod: Surface<f64>,
    /// The flat unit wall.
    pub(crate) wall: NurbsSurface<f64>,
    /// The carrier, one of the two lines.
    pub(crate) carrier: NurbsCurve3<f64>,
    /// Its pcurve on the wall.
    pub(crate) pcurve: NurbsCurve2<f64>,
    /// The extent the ladder's widest rung is read from.
    pub(crate) extent: f64,
    /// The band.
    pub(crate) band: Band,
}

/// How many spans [`SpansOnly`]'s pcurve holds.
#[cfg(test)]
const SPANS_ONLY_SPANS: usize = 100;

/// [`SpansOnly`]'s pose.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::cast_precision_loss)]
pub(crate) fn spans_only() -> SpansOnly {
    let (c, r) = (0.0023_f64, 0.0024_f64);
    let s2 = 2f64.sqrt();
    let (bm, h) = (0.05, (r * r - c * c).sqrt());
    let ba = bm - c * s2;
    let rod = Surface::Cylinder {
        frame: geom::Frame::new(
            geom_core::Point3::new(0.0, bm, h),
            geom_core::Vec3::new(1.0, 1.0, 0.0) * (1.0 / s2),
            geom_core::Vec3::new(0.0, 0.0, 1.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let p3 = geom_core::Point3::new;
    let wall = NurbsSurface::new(
        lin(),
        lin(),
        vec![
            p3(0.0, 0.0, 0.0),
            p3(0.0, 1.0, 0.0),
            p3(1.0, 0.0, 0.0),
            p3(1.0, 1.0, 0.0),
        ],
        vec![1.0; 4],
    )
    .unwrap();
    let (u0, u1, n) = (0.40, 0.41, SPANS_ONLY_SPANS);
    let knots = [0.0, 0.0]
        .into_iter()
        .chain((1..n).map(|k| k as f64 / n as f64))
        .chain([1.0, 1.0])
        .collect();
    let pcurve = NurbsCurve2::new(
        KnotVector::clamped(knots, 1).unwrap(),
        (0..=n)
            .map(|k| u0 + (u1 - u0) * k as f64 / n as f64)
            .map(|u| geom_core::Point2::new(u, u + ba))
            .collect(),
        vec![1.0; n + 1],
    )
    .unwrap();
    let carrier = NurbsCurve3::new(
        lin(),
        vec![p3(u0, u0 + ba, 0.0), p3(u1, u1 + ba, 0.0)],
        vec![1.0; 2],
    )
    .unwrap();
    SpansOnly {
        rod,
        wall,
        carrier,
        pcurve,
        extent: 0.08,
        band: Band::new(1e-4, 1e-3).unwrap(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
impl SpansOnly {
    /// The carrier's two end points, as the probe's end boxes.
    pub(crate) fn ends(&self) -> [Box3; 2] {
        [0.0, 1.0].map(|t| {
            let p = self.carrier.eval(t);
            Box3 {
                x: Interval::from_certified(p.x),
                y: Interval::from_certified(p.y),
                z: Interval::from_certified(p.z),
            }
        })
    }

    /// The carrier certified on the chart lane, limb 3 alone
    /// ([`certify_located`]).
    pub(crate) fn certified(&self) -> Result<SsiCertificate, SsiError> {
        let lane = Lane::Chart {
            partner: &self.rod,
            wall: super::ChartedNurbs::mint(&self.wall).unwrap(),
            pcurve: &self.pcurve,
        };
        certify_located(&self.carrier, lane, self.extent, self.band, Limbs::Tube)
            .map_err(|l| l.error)
    }

    /// The pcurve with its last `m` spans one span: the same line, its
    /// knots `k / n` but those of the last `m` spans.
    #[allow(clippy::cast_precision_loss)]
    pub(crate) fn pcurve_merging_last(&self, m: usize) -> NurbsCurve2<f64> {
        let n = SPANS_ONLY_SPANS;
        let kept: Vec<f64> = (0..=n - m)
            .chain([n])
            .map(|k| k as f64 / n as f64)
            .collect();
        let knots = [0.0]
            .into_iter()
            .chain(kept.iter().copied())
            .chain([1.0])
            .collect();
        NurbsCurve2::new(
            KnotVector::clamped(knots, 1).unwrap(),
            kept.iter().map(|&t| self.pcurve.eval(t)).collect(),
            vec![1.0; kept.len()],
        )
        .unwrap()
    }

    /// The branch of the carrier and its pcurve under `certificate`.
    pub(crate) fn branch(&self, certificate: SsiCertificate) -> super::SsiBranch {
        super::SsiBranch::stand_in(self.carrier.clone(), self.pcurve.clone(), certificate, 0.5)
    }
}

/// **Whether the chart probe proves a branch's chart certificate** at
/// the rung, pads, node boxes and layout it records: the probe
/// ([`probe_tube_chart`]) over the wall `net` against the partner's
/// `form`, judged by the rule [`limb_three`] takes a rung by
/// ([`Rung::certifies`]: a graph proved one arc, its margin decided at
/// the band), at an extent of a metre, the rows' walls' size. A row
/// that hand-builds a chart certificate asserts it, so the row rests on
/// windows the kernel could have proved.
#[cfg(test)]
pub(crate) fn chart_proves(
    branch: &super::SsiBranch,
    net: &NurbsSurface<f64>,
    form: &super::residual::ImplicitForm,
    band: Band,
) -> Result<(), ChartProofMiss> {
    let SsiTube::Chart {
        rung,
        pad_u,
        pad_v,
        nodes,
        layout,
    } = branch.certificate().tube
    else {
        return Err(ChartProofMiss::NoChartTube);
    };
    let pcurve = branch
        .pcurve_b
        .as_ref()
        .ok_or(ChartProofMiss::NoWallPcurve)?;
    let ends = [branch.params().0, branch.params().1].map(|t| {
        let p = branch.carrier().eval(t);
        Box3 {
            x: Interval::from_certified(p.x),
            y: Interval::from_certified(p.y),
            z: Interval::from_certified(p.z),
        }
    });
    let probed = probe_tube_chart(
        pcurve,
        &NurbsBoxes::new(net),
        ChartPhi(form),
        (rung, (pad_u, pad_v), nodes, layout),
        (ends, band),
        ChainRead::Whole,
    )
    .map_err(ChartProofMiss::Refused)?
    .ok_or(ChartProofMiss::NoChain)?;
    match probed.certifies(1.0, band) {
        Ok(Some(_)) => Ok(()),
        Err(e) => Err(ChartProofMiss::Margin(e)),
        Ok(None) => Err(ChartProofMiss::NotProved {
            clearance: probed.clearance,
            one_arc: probed.one_arc,
        }),
    }
}

/// Why [`chart_proves`] does not prove a branch's chart certificate.
/// Rows match on the variant and print the rest.
#[cfg(test)]
#[derive(Debug)]
#[allow(dead_code)]
pub(crate) enum ChartProofMiss {
    /// The certificate is no chart tube.
    NoChartTube,
    /// The branch carries no wall pcurve.
    NoWallPcurve,
    /// The probe refused.
    Refused(SsiError),
    /// The probe laid no chain at the recorded pads.
    NoChain,
    /// A graph proved one arc, its margin refused at the band.
    Margin(SsiError),
    /// The chain is not a graph proved one arc: what the probe read.
    NotProved {
        /// The chain's clearance.
        clearance: Option<Clearance>,
        /// The one-arc proof's outcome.
        one_arc: Option<Result<(), Shortfall>>,
    },
}

/// Limb 3's ladder: probe each rung, widest first, and take the first
/// whose chain is a graph (zero-free margin) and, where one arc was
/// asked, proved one arc. That rung's margin is decided once
/// ([`tube_transversality`]).
///
/// With no rung taken, the refusal is the narrowest rung's:
/// - a rung whose enclosure held zero is decided as the enclosure it is
///   ([`tube_transversality`]): a sliver where it lies wholly inside the
///   zero band, an escalation otherwise;
/// - a rung that was a graph but not one arc refuses
///   [`SsiError::TubeNotOneArc`] with what that rung found, and how many
///   such rungs were read whole (the chart arm passes some by,
///   [`climb_tube`]).
///
/// A narrower rung is the more specific reading of the same carrier, so
/// it speaks over every wider one.
fn limb_three<T: Decide>(
    span: (f64, T),
    band: Band,
    mut probe: impl FnMut(f64) -> Result<Option<Rung>, SsiError>,
) -> Result<(Rung, f64), SsiError> {
    climb_tube(span, band, ChainRead::Whole, |radius, _| {
        probe(radius).map(Probed::Read)
    })
}

/// What a probe made of a rung ([`climb_tube`]).
// Matched as soon as it is answered, and never stored.
#[allow(clippy::large_enum_variant)]
enum Probed {
    /// The rung, read.
    Read(Option<Rung>),
    /// Not read whole, for something in it refuses it: a window whose piece
    /// was refused already ([`chart_ladder`]), or what cut its reading short
    /// ([`Rung::cut_short`]). It is not one arc.
    PassedBy,
}

impl Probed {
    /// What a chain read as far as a [`ChainRead`] says is of its rung.
    fn of(rung: Option<Rung>) -> Self {
        match rung {
            Some(rung) if rung.cut_short => Self::PassedBy,
            read => Self::Read(read),
        }
    }
}

/// What a ladder's rungs read, none of them taken ([`climb_tube`]).
#[derive(Default)]
struct Tally {
    /// How many were graphs and not proved one arc.
    not_one_arc: u32,
    /// How many measured no clearance.
    refused: u32,
    /// The narrowest that measured one.
    narrowest: Option<(Rung, Clearance)>,
}

impl Tally {
    /// Takes `rung`, narrower than any that answered, into the tally;
    /// whether it measured a clearance.
    fn note(&mut self, rung: Rung) -> bool {
        let Some(clearance) = rung.clearance else {
            self.refused += 1;
            return false;
        };
        // A graph whose proof did not run never reads as proved.
        if clearance.clear().is_some() {
            self.not_one_arc += 1;
        }
        self.narrowest = Some((rung, clearance));
        true
    }
}

/// [`limb_three`] with each rung's chain read as far as `first` on the
/// climb, over a probe that may pass a rung by: not read it whole, for
/// something it read there refuses it. Where no rung is taken and one
/// narrower than the narrowest that answered was passed by, the refusal is
/// read off whole chains, from the narrowest passed by up to the first
/// that answers. A rung passed by is never proved, so a proof and a refusal
/// alike are what reading every rung whole gives (but for the count of
/// rungs, which is of those read whole). For an error of the probe's own
/// that rests on one raised at a rung being raised at every narrower one
/// ([`probe_tube_chart`]): a rung cut short may stop before the window that
/// raises it, and a narrower one read whole raises it then. A ladder that
/// proves nothing costs a part of each rung's chain and one whole one, and
/// another whole one for each narrower rung whose whole chain answers
/// nothing.
///
/// # Errors
///
/// As [`limb_three`].
fn climb_tube<T: Decide>(
    (widest, extent): (f64, T),
    band: Band,
    first: ChainRead,
    mut probe: impl FnMut(f64, ChainRead) -> Result<Probed, SsiError>,
) -> Result<(Rung, f64), SsiError> {
    // The ladder is materialised so its EMPTINESS is a distinguishable
    // outcome. An empty ladder means every rung fell below the floor —
    // a structural fact about extent against ε, decided before any box
    // is probed — and it must refuse as itself rather than fall through
    // to the no-rung-answered path below with a manufactured margin.
    let ladder: Vec<f64> = tube_ladder(widest, band).collect();
    if ladder.is_empty() {
        return Err(SsiError::TubeLadderEmpty {
            extent: widest,
            floor: SSI_TUBE_RADIUS * band.zero(),
        });
    }
    let mut tally = Tally::default();
    // The rungs passed by since the narrowest that answered.
    let mut passed: Vec<f64> = Vec::new();
    let search = geom_core::work::Search::open();
    for radius in ladder.iter().copied() {
        search.round();
        let rung = match probe(radius, first)? {
            Probed::Read(Some(rung)) => rung,
            Probed::Read(None) => continue,
            Probed::PassedBy => {
                passed.push(radius);
                continue;
            }
        };
        // question-mark: which — limb_three's ladder over radii: the rung that certifies is
        // the certificate's tube.
        if let Some(t) = rung.certifies(extent, band)? {
            return Ok((rung, t));
        }
        if tally.note(rung) {
            passed.clear();
        }
    }
    for radius in passed.into_iter().rev() {
        if let Probed::Read(Some(rung)) = probe(radius, ChainRead::Whole)?
            && tally.note(rung)
        {
            break;
        }
    }
    let Tally {
        not_one_arc,
        refused,
        narrowest,
    } = tally;
    let Some((rung, clearance)) = narrowest else {
        // Rungs were offered and none answered. Structural, and it
        // carries no margin: nothing was ever measured, so there is no
        // honest number to report.
        #[allow(clippy::cast_possible_truncation)]
        return Err(SsiError::TubeProbeSilent {
            rungs: ladder.len() as u32,
            refused,
        });
    };
    let shortfall = match (clearance.clear().is_some(), rung.one_arc) {
        (true, Some(Err(shortfall))) => shortfall,
        (true, _) => Shortfall::Undecided,
        (false, _) => {
            let t = tube_transversality(clearance, extent, (rung.boxes, rung.stop), band)?;
            return Ok((rung, t));
        }
    };
    let cause = match shortfall {
        Shortfall::Count(solutions) => OneArcRefusal::Count { solutions },
        Shortfall::Unlinked => OneArcRefusal::Unlinked,
        Shortfall::Short => OneArcRefusal::Short,
        Shortfall::JoinsArms => OneArcRefusal::JoinsArms,
        Shortfall::AlongSide(chart) => OneArcRefusal::AlongSide { chart },
        Shortfall::EndOnSides(sides) => OneArcRefusal::EndOnSides { sides },
        Shortfall::NodeUnclaimed { end, half, node } => {
            OneArcRefusal::NodeUnclaimed { end, half, node }
        }
        // The walk read no margin it could classify, and the funnel
        // records that as it records any unreadable one; an unreadable
        // margin never classifies positive.
        Shortfall::Undecided | Shortfall::EndUndecided(_) => {
            match decide_positive(
                SectionLimbRead::TubeOneArc,
                Margin::of(T::from_f64(f64::NAN)),
                band,
            ) {
                Err(cause) => match shortfall {
                    Shortfall::EndUndecided(end) => OneArcRefusal::EndUndecided {
                        end,
                        cause: cause.erased(),
                    },
                    _ => OneArcRefusal::Undecided(cause.erased()),
                },
                Ok(()) => {
                    return Err(SsiError::TubeProbeSilent {
                        rungs: not_one_arc,
                        refused: 0,
                    });
                }
            }
        }
    };
    Err(SsiError::TubeNotOneArc {
        rungs: not_one_arc,
        cause,
    })
}

/// **The narrowest proving rung** (C2): the narrowest rung of the
/// ladder below the tube's whose own cover is a graph **and** proved
/// one arc, read from the ladder's floor up, with its box count; the
/// tube's rung and count where none below it proves. A graph alone is
/// not taken: the pad and the winding rest on the one arc. Like the
/// ladder it is structure: a zero-free enclosure and a one-arc proof
/// are certified whatever their size, and the one banded decision stays
/// the tube's ([`tube_transversality`]).
fn narrowest_proving(
    (widest, band): (f64, Band),
    (radius, boxes): (f64, u32),
    probe: impl Fn(f64) -> Option<Rung>,
) -> NarrowRung {
    let below: Vec<f64> = tube_ladder(widest, band).filter(|r| *r < radius).collect();
    below
        .into_iter()
        .rev()
        .find_map(|rung| {
            let read = probe(rung)?;
            read.proved().then_some(NarrowRung {
                rung,
                boxes: read.boxes,
            })
        })
        .unwrap_or(NarrowRung {
            rung: radius,
            boxes,
        })
}

/// The certificate the three limbs proved: `clearance` the zero-free
/// lower bound limb 3 cleared ([`tube_transversality`]), and `extent`
/// what it was levered at.
fn certificate<T: geom_core::CertifiedBounds>(
    (on_locus, hull_sup): (Option<OnLocus>, f64),
    (rung, clearance): (Rung, f64),
    extent: T,
) -> SsiCertificate {
    let levered = Interval::from_certified(extent) * Interval::from_bounds(clearance, clearance);
    SsiCertificate {
        on_locus,
        hull_sup,
        tube: rung.tube,
        tube_transversality: certified_lo(levered),
        tube_boxes: rung.boxes,
    }
}

/// An operand of limbs 1 and 2: what [`incidence_limbs`] reads of it,
/// and nothing a tube needs (no chart speeds).
#[derive(Clone, Copy)]
enum IncidenceOperand<'a, T: geom_core::CertifiedBounds> {
    /// An analytic surface, read through its implicit form.
    Analytic(&'a Surface<T>),
    /// A spline chart with the channels it closes in, read through the
    /// carrier's image on it.
    Chart(&'a NurbsSurface<T>, NetClosure, &'a NurbsCurve2<T>),
}

/// **Limbs 1 and 2 against each of `operands`**: what limb 1 sampled,
/// `None` where no operand is sampled, and the carrier's certified sup-norm
/// distance over `params`, the worst over the operands. An analytic operand reads its
/// implicit form; a chart, the certificate of the carrier's pcurve row on
/// it, one bound over the whole span that no sample is read beside
/// ([`chart_limbs`]). Incidence alone: nothing here reads how the operands
/// meet, which is limb 3's and the lanes' transversality's.
///
/// # Errors
///
/// Either limb's refusal with its measured bound.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: its limbs 1-2 alone, which certify_branch
// calls, at the same bound
fn incidence_limbs<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    operands: &[IncidenceOperand<'_, T>],
    band: Band,
    at: &mut Refused,
) -> Result<(Option<OnLocus>, f64), SsiError> {
    let (mut on_locus, mut hull_sup) = (None, 0.0_f64);
    for op in operands {
        let hull = match *op {
            IncidenceOperand::Analytic(s) => {
                let (max, hull) = analytic_limbs(carrier, params, s, band, at)?;
                let own = OnLocus::scheduled(max);
                on_locus = Some(on_locus.map_or(own, |worst: OnLocus| worst.worst(own)));
                hull
            }
            IncidenceOperand::Chart(s, closure, p) => {
                chart_limbs(carrier, params, p, (s, closure), band, at)?
            }
        };
        hull_sup = crate::carrier_net::widest(hull_sup, hull);
    }
    Ok((on_locus, hull_sup))
}

/// Which limbs a certificate asks: all three in order, or limb 3 alone,
/// which refinement asks once of a carrier whose refused residual
/// stopped falling ([`super::refine::refine_by_certificate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Limbs {
    /// Limbs 1, 2 and 3, refusing at the first that refuses.
    All,
    /// Limb 3 alone: whether the carrier's tube holds one arc.
    Tube,
}

/// What a carrier is certified against. Each arm carries its own
/// lane's inputs, so no lane reads another's; limb 3 proves the same
/// theorem on each, over the region it is cut to.
pub(crate) enum Lane<'a, T: geom_core::CertifiedBounds> {
    /// At rest, any operand pair: an ℝ³ chain is cut to nothing, a chart
    /// chain to the wall's knot rectangle.
    AtRest {
        /// The first operand.
        a: &'a SsiOperand<'a, T>,
        /// The second operand.
        b: &'a SsiOperand<'a, T>,
        /// The first operand's pcurve, where both are NURBS charts.
        pcurve_a: Option<&'a NurbsCurve2<T>>,
        /// The second operand's pcurve, where it is a NURBS wall.
        pcurve_b: Option<&'a NurbsCurve2<T>>,
    },
    /// A chart search's branch against a residual side, a plane × NURBS
    /// or a residual × NURBS search's, its chain cut to the wall's knot
    /// rectangle, which the search banks.
    Chart {
        /// The partner: a plane, cylinder, cone, sphere or torus.
        partner: &'a Surface<T>,
        /// The wall, its chart speeds minted.
        wall: super::ChartedNurbs<'a, T>,
        /// The wall's pcurve.
        pcurve: &'a NurbsCurve2<T>,
    },
    /// A NURBS × NURBS search's branch, its chain cut to the product of
    /// the two knot rectangles, which the search banks.
    Pair {
        /// The first chart, its speeds minted.
        a: super::ChartedNurbs<'a, T>,
        /// The second chart, its speeds minted.
        b: super::ChartedNurbs<'a, T>,
        /// The first chart's pcurve.
        pcurve_a: &'a NurbsCurve2<T>,
        /// The second chart's pcurve.
        pcurve_b: &'a NurbsCurve2<T>,
    },
    /// An ℝ³ search's branch, its chain cut to the box the search is
    /// confined to and banks the tube over.
    Spatial {
        /// The two analytic surfaces.
        pair: (&'a Surface<T>, &'a Surface<T>),
        /// The search's box.
        searched: Box3,
    },
}

/// Where limb 1 or 2 refused a carrier: the parameter interval `[lo,
/// hi]`, a point for a limb-1 sample.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RefusedSpan {
    /// The interval's start.
    pub(crate) lo: f64,
    /// The interval's end.
    pub(crate) hi: f64,
}

/// What limbs 1 and 2 leave refinement where they refuse a carrier.
#[derive(Debug, Default)]
pub(crate) struct Refused {
    /// The parameter intervals the refusal lies in.
    pub(crate) spans: Vec<RefusedSpan>,
    /// The refusal, once a limb refused on a margin that is a number.
    pub(crate) refusal: Option<LimbRefusal>,
}

/// A limb-1 or limb-2 refusal, as the refusing limb recorded it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LimbRefusal {
    /// The limb that refused.
    pub(crate) limb: SsiLimb,
    /// What the classifier saw, for the round's report.
    pub(crate) margin: geom_core::MarginDiag,
    /// What refinement drives down.
    pub(crate) residual: RefusedResidual,
    /// Whether it is limb 2's hold of the image to its chart's knot
    /// rectangle ([`chart_domain_limb`]) rather than a bound on a residual.
    pub(crate) rectangle: bool,
}

impl LimbRefusal {
    /// The round's report: definite or in the band, as the residual is.
    pub(crate) fn round(self) -> RoundMargin {
        match self.residual {
            RefusedResidual::Over(_) | RefusedResidual::Floor(_) => RoundMargin::Over(self.margin),
            RefusedResidual::InBand => RoundMargin::InBand(self.margin),
        }
    }
}

/// A certificate's refusal, with where on the carrier limbs 1 and 2
/// refused it.
#[derive(Debug)]
pub(crate) struct Located {
    /// The refusal, as [`certify_branch`] reports it.
    pub(crate) error: SsiError,
    /// Where it lies and what its limb read, for a refusal of limb 1 or
    /// 2 on a margin that is a number; `None` for every other refusal,
    /// which names no part of the carrier.
    pub(crate) at: Option<Box<Spans>>,
}

/// A located refusal: the limb's refusal, and the parameter intervals
/// whose residual did not clear the band's zero, a limb-1 sample as a
/// point interval.
#[derive(Debug)]
pub(crate) struct Spans {
    /// The refusal.
    pub(crate) refusal: LimbRefusal,
    /// The carrier's parameter intervals the refusal lies in.
    pub(crate) spans: Vec<RefusedSpan>,
}

/// A refusal the certificate does not locate.
impl From<SsiError> for Located {
    fn from(error: SsiError) -> Self {
        Self { error, at: None }
    }
}

/// [`certify_branch`] at `f64`, locating a limb-1 or limb-2 refusal on
/// the carrier. A limb-3 refusal is not located: it reads the tube as one
/// claim, and refinement answers it on the whole carrier
/// ([`super::refine`]).
///
/// # Errors
///
/// As [`certify_branch`], with the refused intervals.
pub(crate) fn certify_located(
    carrier: &NurbsCurve3<f64>,
    lane: Lane<'_, f64>,
    extent: f64,
    band: Band,
    limbs: Limbs,
) -> Result<SsiCertificate, Located> {
    let mut refused = Refused::default();
    let (params, carrier) = (
        carrier.domain(),
        Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
    );
    certify_branch(&carrier, params, lane, extent, band, limbs, &mut refused)
        .map_err(|error| Located::of(error, refused))
}

impl Located {
    /// `error` with what the refusing limb recorded of it in `refused`.
    fn of(error: SsiError, refused: Refused) -> Self {
        let at = match refused.refusal {
            Some(refusal) if !refused.spans.is_empty() => Some(Box::new(Spans {
                refusal,
                spans: refused.spans,
            })),
            _ => None,
        };
        Self { error, at }
    }
}

/// **The one refusal order of an image's own reading**, wherever a
/// carrier is read against an analytic partner and a spline wall (the
/// trace, the residual lane and the incidence lane): its miss at its
/// finest ([`SsiLimb::ImageMiss`], decided or escalated), its miss with
/// its work run out ([`crate::WallImageStop::Spent`]), or limb 1's
/// reading of a foot the carrier stands off past the band
/// ([`SsiLimb::OnLocus`], or `carrier_image`'s `OffWall` as a lane
/// carries it, [`crate::WallImageStop::OffWall`]). Each may be
/// the carrier's own fault (one no net encloses, one off the partner),
/// so what the partner's limbs 1 and 2 refuse of the carrier alone
/// stands first, and the image's reading stands where they hold. Any
/// other refusal stands as itself. A spline pair has no analytic
/// partner, and its image's reading stands.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the one refusal order of a wall image's miss
// beside an analytic partner; it reads no bracket of its own, and calls analytic_limbs on the
// partner at that function's bound and nothing wider
pub(crate) fn partner_before_image_miss<T: Decide + Bounds + CertifiedEnclosure>(
    missed: SsiError,
    carrier: &Curve3<T>,
    params: (T, T),
    partner: &Surface<T>,
    band: Band,
    at: &mut Refused,
) -> SsiError {
    if !matches!(
        missed,
        SsiError::CertificateLimb {
            limb: SsiLimb::ImageMiss | SsiLimb::OnLocus,
            ..
        } | SsiError::CertificateEscalated {
            limb: SsiLimb::ImageMiss | SsiLimb::OnLocus,
            ..
        } | SsiError::WallImage(
            crate::WallImageStop::OffWall { .. } | crate::WallImageStop::Spent(_)
        )
    ) {
        return missed;
    }
    match analytic_limbs(carrier, params, partner, band, at) {
        Err(partner) => partner,
        Ok(_) => missed,
    }
}

/// **A wall image's refusal for a traced carrier**, located on it where
/// refinement can answer it, as [`certify_located`] locates a
/// certificate's:
///
/// - the image's own readings beside an analytic `partner` stand behind
///   the partner's limbs ([`partner_before_image_miss`]), located as
///   those limbs locate them;
/// - a carrier off the wall past the band (`carrier_image`'s `OffWall`)
///   is the image's own stop ([`crate::WallImageStop::OffWall`], as the
///   mint and rest carry it), located as limb 1's refusal is at every
///   parameter the foot path stood past the band at, each a point span;
/// - any other refusal is not located: no density of samples answers a
///   foot that does not settle, an ambiguous branch or an image out of
///   work.
pub(crate) fn located_image_refusal(
    refusal: crate::carrier_image::ImageRefusal,
    carrier: &NurbsCurve3<f64>,
    partner: Option<&Surface<f64>>,
    band: Band,
) -> Located {
    use crate::carrier_image::ImageRefusal as I;
    let reading = matches!(refusal, I::Miss(_) | I::Spent(_) | I::OffWall { .. });
    if let (true, Some(partner)) = (reading, partner) {
        let mut refused = Refused::default();
        if let Err(partner) = analytic_limbs(
            &Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
            carrier.domain(),
            partner,
            band,
            &mut refused,
        ) {
            return Located::of(partner, refused);
        }
    }
    match refusal {
        I::OffWall {
            t,
            read,
            distance,
            all,
            every_sheet,
        } => match *read {
            SsiError::CertificateLimb { limb, margin } => Located {
                error: SsiError::WallImage(crate::WallImageStop::OffWall {
                    t,
                    distance,
                    margin,
                    every_sheet,
                }),
                at: Some(Box::new(Spans {
                    refusal: LimbRefusal {
                        limb,
                        margin,
                        residual: RefusedResidual::Over(distance),
                        rectangle: false,
                    },
                    spans: all
                        .into_iter()
                        .map(|t| RefusedSpan { lo: t, hi: t })
                        .collect(),
                })),
            },
            read => Located::from(
                I::OffWall {
                    t,
                    read: Box::new(read),
                    distance,
                    all,
                    every_sheet,
                }
                .into_lane::<SsiError>(),
            ),
        },
        other => Located::from(other.into_lane::<SsiError>()),
    }
}

/// Certify a fitted rung-3 carrier on its [`Lane`] — all three limbs, in
/// order, refusing typed at the first failure.
///
/// # Errors
///
/// [`SsiError::CertificateLimb`] naming the limb,
/// [`SsiError::TubeStraddles`] for the sliver case,
/// [`SsiError::TubeNotOneArc`] where a search's tube was a graph but not
/// proved one arc, [`SsiError::ChartSpeed`] when the chart is constant
/// across the locus over a tube window,
/// [`SsiError::CertificateEscalated`] naming the limb whose trilean
/// escalated.
///
/// `extent` is the caller's named feature extent, which levers limb 3's
/// transversality clearance and sets the tube ladder's widest rung.
///
/// The tolerance is `band`'s and only `band`'s. A linear band's
/// `zero()` **is** the run's ε, and every threshold this function
/// applies — the three limbs' trileans and the tube ladder's floor —
/// reads it from there, so there is no second number a caller could
/// certify at.
///
/// A limb-1 or limb-2 refusal is located on the carrier in `at`
/// ([`Refused`]), with its refused residual, for
/// [`super::refine::refine_by_certificate`].
///
/// The carrier is of any kind, `params` its edge's interval: a spline
/// spans its own knot domain, any other carrier `params`
/// ([`crate::carrier_net::carrier_span`]), and limbs 1–2 read it through
/// the carrier-enclosure door. The ℝ³ tube of two analytic operands
/// reads a spline's control net ([`CoverBase`]) and refuses any other
/// carrier ([`BOX_CHAIN_NEEDS_SPLINE`]).
// bounds: rung3 — M6-2, the SSI rung-3 certificate
pub(crate) fn certify_branch<T: Decide + Bounds + CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    lane: Lane<'_, T>,
    extent: T,
    band: Band,
    limbs: Limbs,
    at: &mut Refused,
) -> Result<SsiCertificate, SsiError> {
    // Limb 3 reads its theorem over the region the search is cut to: an
    // ℝ³ search's cube; the wall's knot rectangle, which every chart
    // enclosure is clipped to.
    let searched = match lane {
        Lane::Spatial { searched, .. } => Some(searched),
        Lane::AtRest { .. } | Lane::Chart { .. } | Lane::Pair { .. } => None,
    };
    // The pair the first two limbs read, the pcurve beside the second.
    let (first, second);
    let (a, b, pcurve_a, pcurve_b) = match lane {
        Lane::AtRest {
            a,
            b,
            pcurve_a,
            pcurve_b,
        } => (a, b, pcurve_a, pcurve_b),
        Lane::Chart {
            partner,
            wall,
            pcurve,
        } => {
            (first, second) = (SsiOperand::Analytic(partner), SsiOperand::Nurbs(wall));
            (&first, &second, None, Some(pcurve))
        }
        Lane::Pair {
            a,
            b,
            pcurve_a,
            pcurve_b,
        } => {
            (first, second) = (SsiOperand::Nurbs(a), SsiOperand::Nurbs(b));
            (&first, &second, Some(pcurve_a), Some(pcurve_b))
        }
        Lane::Spatial { pair, .. } => {
            (first, second) = (SsiOperand::Analytic(pair.0), SsiOperand::Analytic(pair.1));
            (&first, &second, None, None)
        }
    };
    // Each chart's closure, read once for the three limbs.
    let closure = |op: &SsiOperand<'_, T>| match op {
        SsiOperand::Analytic(_) => None,
        SsiOperand::Nurbs(s) => Some(NetClosure::of(s.surface(), band)),
    };
    let closures = [closure(a), closure(b)];
    let asked: &[_] = match limbs {
        Limbs::All => &[(a, closures[0], pcurve_a), (b, closures[1], pcurve_b)],
        Limbs::Tube => &[],
    };
    let operands = asked
        .iter()
        .map(|&(op, closure, pc)| match (op, closure) {
            (SsiOperand::Analytic(s), _) => Ok(IncidenceOperand::Analytic(s)),
            (SsiOperand::Nurbs(s), Some(closure)) => pc
                .map(|p| IncidenceOperand::Chart(s.surface(), closure, p))
                .ok_or(SsiError::UnsupportedCertificate {
                    what: NURBS_LIMBS_NEED_PCURVE,
                }),
            (SsiOperand::Nurbs(_), None) => unreachable!("a chart's closure is read above"),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (on_locus, hull_sup) = incidence_limbs(carrier, params, &operands, band, at)?;
    let enclosed = geom_core::scalar_map::Reads::read_brackets(carrier);
    let ends = enclosed_ends(&enclosed, params);
    // The extent levers the clearance; its upper end is the ladder's
    // widest rung.
    let widest = extent.ends().map_or(f64::NAN, Ends::hi);
    // The carrier's point where an image is cut at a seam: an end both
    // pieces' tubes are held to, wherever the cut had been.
    let at_cut = |t: f64| Box3::point_of(enclosed.eval_at(t));
    let tube = |a: &SsiOperand<'_, T>, b: &SsiOperand<'_, T>| -> Result<_, SsiError> {
        Ok(match (a, b) {
            (SsiOperand::Analytic(s1), SsiOperand::Analytic(s2)) => {
                let Curve3::Nurbs(net) = carrier else {
                    return Err(SsiError::UnsupportedCertificate {
                        what: BOX_CHAIN_NEEDS_SPLINE,
                    });
                };
                let read = spatial_tube(net, (s1, s2), (searched, ends), (widest, extent), band);
                // An edge at rest that the world's axes do not prove is read
                // again in the pair's own frame, and either proof is one. A
                // search's cube is a box along the world's axes, so its tube
                // is read along them alone; its edge keeps that proof.
                let seated = match (&read, searched) {
                    (Err(_), None) => SeatedPair::of(net, (s1, s2)),
                    _ => None,
                };
                let again = seated.and_then(|SeatedPair { net, pair: [a, b] }| {
                    let ends = enclosed_ends_of(&net);
                    spatial_tube(&net, (&a, &b), (None, ends), (widest, extent), band).ok()
                });
                match again {
                    Some(proof) => proof,
                    None => read?,
                }
            }
            (SsiOperand::Analytic(partner), SsiOperand::Nurbs(n))
            | (SsiOperand::Nurbs(n), SsiOperand::Analytic(partner)) => {
                let Some(p) = pcurve_b else {
                    return Err(SsiError::UnsupportedCertificate {
                        what: "the chart uniqueness tube needs the traced pcurve",
                    });
                };
                let form = chart_partner_form(partner)?;
                let phi = ChartPhi(&form);
                let Some(closure) = closures[0].or(closures[1]) else {
                    unreachable!("a chart's closure is read above")
                };
                let laid =
                    crate::chart_cover::laps::between_seams([(n.surface(), p, closure)], band)?;
                let pieces: Vec<&NurbsCurve2<T>> = match &laid {
                    None => vec![p],
                    Some(pieces) => pieces.iter().map(|[p]| p).collect(),
                };
                let nodes = nodes_of(&pieces, |p| node_ends(p, n, &form, band));
                let last = pieces.len() - 1;
                // A piece's own nodes are the carrier's, at its ends.
                let own = |k| [nodes[0].filter(|_| k == 0), nodes[1].filter(|_| k == last)];
                // Each piece's chain, whose windows at a rung the ladder asks
                // one of and the probe reads. The pad per axis: the
                // rung ÷ the operand's minted chart speed along that axis.
                // The padded windows are the proved region and the
                // certificate records them; the rung is the ladder's label,
                // not a metre bound on that region (a window's corner can
                // sit farther than the rung from the carrier).
                let chains: Vec<_> = pieces
                    .iter()
                    .enumerate()
                    .map(|(k, p)| Chain::of(p, own(k)))
                    .collect();
                let windows = |radius, layout| {
                    let pad = n.speeds().pad(radius);
                    let laid = chains.iter().map(|c| Some(c.windows(pad, layout)?.1));
                    Some(laid.collect::<Option<Vec<_>>>()?.concat())
                };
                let refuses =
                    |w: &ChartWindow| super::one_arc::refuses_window(n.boxes(), phi, w, band);
                chart_ladder(
                    (widest, extent),
                    band,
                    windows,
                    refuses,
                    |radius, layout, read| {
                        let pad = n.speeds().pad(radius);
                        one_rung(chains.iter().enumerate(), |(k, chain)| {
                            probe_chain(
                                chain,
                                n.boxes(),
                                phi,
                                (radius, pad, layout),
                                (piece_ends(&pieces, k, ends, at_cut), band),
                                read,
                            )
                        })
                        .map(|rung| rung.map(|rung| rung.between_nodes(nodes)))
                    },
                )?
            }
            (SsiOperand::Nurbs(na), SsiOperand::Nurbs(nb)) => {
                let (Some(pa), Some(pb)) = (pcurve_a, pcurve_b) else {
                    return Err(SsiError::UnsupportedCertificate {
                        what: "the two-chart uniqueness tube needs both traced pcurves",
                    });
                };
                let [Some(closes_a), Some(closes_b)] = closures else {
                    unreachable!("a chart's closure is read above")
                };
                let laid = crate::chart_cover::laps::between_seams(
                    [(na.surface(), pa, closes_a), (nb.surface(), pb, closes_b)],
                    band,
                )?;
                let pieces: Vec<_> = match &laid {
                    None => vec![(pa, pb)],
                    Some(pieces) => pieces.iter().map(|[a, b]| (a, b)).collect(),
                };
                limb_three((widest, extent), band, |radius| {
                    let pads = (na.speeds().pad(radius), nb.speeds().pad(radius));
                    one_rung(pieces.iter().copied(), |piece| {
                        Ok(probe_tube_pair(piece, (na, nb), (radius, pads), band))
                    })
                })?
            }
        })
    };
    // Limb 3 on each chart's own cells first, and where that refuses, on
    // the certificate's grid (`ChartedNurbs::certificate_grid`), whose
    // finer cells read the chart's speeds and enclosures tighter. A
    // trace's certificate and the edge certificate at rest take the same
    // two steps, so the two read one chart operand.
    let three = match tube(a, b) {
        Ok(three) => three,
        Err(own) => {
            let grid_of = |op: &SsiOperand<'_, T>| match op {
                SsiOperand::Nurbs(n) => n.certificate_grid(),
                SsiOperand::Analytic(_) => None,
            };
            let (grid_a, grid_b) = (grid_of(a), grid_of(b));
            if grid_a.is_none() && grid_b.is_none() {
                return Err(own);
            }
            fn on_grid<'g, T: geom_core::CertifiedBounds>(
                op: &SsiOperand<'g, T>,
                grid: Option<&'g super::enclose::CellGrid>,
            ) -> Result<SsiOperand<'g, T>, SsiError> {
                match op {
                    SsiOperand::Nurbs(n) => n.on_certificate_grid(grid).map(SsiOperand::Nurbs),
                    SsiOperand::Analytic(s) => Ok(SsiOperand::Analytic(s)),
                }
            }
            match tube(&on_grid(a, grid_a.as_ref())?, &on_grid(b, grid_b.as_ref())?) {
                Ok(three) => three,
                // A straddle on either step is the certificate's straddle:
                // a node end's grading climbs on it (`ends::Ends::finish`),
                // whichever cells read it.
                Err(grid) => {
                    return Err(match (&own, &grid) {
                        (SsiError::TubeStraddles { .. }, g)
                            if !matches!(g, SsiError::TubeStraddles { .. }) =>
                        {
                            own
                        }
                        _ => grid,
                    });
                }
            }
        }
    };
    Ok(certificate((on_locus, hull_sup), three, extent))
}

/// **Whether limb 3 holds of `form`'s surface at the rung `tube`**: the chain
/// a chart certificate records, laid again over `pcurve` on `wall` at the
/// recorded pads, is a graph and one arc of that surface's section between
/// the carrier's ends, read on the wall's own cells and, where that does not
/// show it, on the certificate's grid, as [`certify_branch`] reads it. It
/// takes the rung that is recorded and climbs to no other, and the pads hold
/// what the chart's speeds are read for, so it asks for none.
///
/// `false` for a tube that is no chart's, and for one that ends at a node: a
/// node is one plane's, and the plane beside it has none there.
pub(crate) fn chart_tube_holds(
    carrier: &NurbsCurve3<f64>,
    (wall, pcurve): (&NurbsSurface<f64>, &NurbsCurve2<f64>),
    form: &super::residual::ImplicitForm,
    tube: &SsiTube,
    band: Band,
) -> bool {
    let &SsiTube::Chart {
        rung,
        pad_u,
        pad_v,
        nodes: nodes @ [None, None],
        layout,
    } = tube
    else {
        return false;
    };
    let closure = NetClosure::of(wall, band);
    let Ok(laid) = crate::chart_cover::laps::between_seams([(wall, pcurve, closure)], band) else {
        return false;
    };
    let pieces: Vec<&NurbsCurve2<f64>> = match &laid {
        None => vec![pcurve],
        Some(pieces) => pieces.iter().map(|[p]| p).collect(),
    };
    let (t0, t1) = carrier.domain();
    let at = |t: f64| Box3::point_of(carrier.eval(t));
    let holds = |boxes: &NurbsBoxes<'_, f64>| {
        let probed = one_rung(pieces.iter().enumerate(), |(k, p)| {
            probe_tube_chart(
                p,
                boxes,
                form,
                (rung, (pad_u, pad_v), nodes, layout),
                (piece_ends(&pieces, k, [at(t0), at(t1)], at), band),
                ChainRead::ToRefusal,
            )
        });
        matches!(probed, Ok(Some(rung)) if rung.proved())
    };
    holds(&NurbsBoxes::new(wall))
        || crate::edge_nurbs::wall_grid(wall)
            .is_some_and(|grid| holds(&NurbsBoxes::on_grid(wall, &grid)))
}

/// **Limb 3 over an image cut at its chart's seams**, one rung of it: the
/// probe over each piece ([`crate::chart_cover::laps::between_seams`]), the
/// one piece there is where it crosses none.
///
/// The wall is its knot rectangle repeated along a closed channel, and each
/// piece's tube is read over the wall's own cells inside the rectangle. So
/// each proves one arc of the locus on its own lap, running from the
/// carrier's point at one end of the piece to that at the other, and two
/// consecutive arcs end on the two boundary rows of the seam between them,
/// each within ε of the one carrier point there. What is proved is one arc
/// in each lap's part of the tube.
///
/// The tube's part past a seam **beside** a piece, in a lap the piece is not
/// in, is not read, as it is not beside an edge that ends on a seam or runs
/// near one
/// (`work/sectarms/limb-3-does-not-read-its-tube-across-a-seam-beside-the-image.md`).
///
/// `None` where a piece is not probed at the rung; the clearance is the
/// least of the pieces', and the first piece not proved speaks.
///
/// # Errors
///
/// The probe's.
fn one_rung<P>(
    pieces: impl Iterator<Item = P>,
    mut probe: impl FnMut(P) -> Result<Option<Rung>, SsiError>,
) -> Result<Option<Rung>, SsiError> {
    let mut whole: Option<Rung> = None;
    for piece in pieces {
        let Some(rung) = probe(piece)? else {
            return Ok(None);
        };
        let folded = match whole {
            None => rung,
            Some(before) => before.with(rung),
        };
        // A piece refused or straddling decides the rung.
        if !is_graph(folded.clearance) {
            return Ok(Some(folded));
        }
        whole = Some(folded);
    }
    Ok(whole)
}

/// The carrier's points at the ends of the piece `k` of its image: the
/// carrier's own `ends` at the first and last, and its point at the cut
/// between two pieces.
fn piece_ends<T: geom_core::SpanLocate>(
    pieces: &[&NurbsCurve2<T>],
    k: usize,
    ends: [Box3; 2],
    at_cut: impl Fn(f64) -> Box3,
) -> [Box3; 2] {
    let start = if k == 0 {
        ends[0]
    } else {
        at_cut(pieces[k].domain().0)
    };
    let end = if k + 1 == pieces.len() {
        ends[1]
    } else {
        at_cut(pieces[k].domain().1)
    };
    [start, end]
}

/// The node ends of a carrier whose image is in `pieces`, by `read`, a
/// piece's own ([`node_ends`]): the first's start and the last's end.
fn nodes_of<P: Copy>(pieces: &[P], read: impl Fn(P) -> NodeHalves) -> NodeHalves {
    match pieces {
        [] => [None, None],
        [one] => read(*one),
        [first, .., last] => [read(*first)[0], read(*last)[1]],
    }
}

/// **Which ends of a chart chain are nodes** (C2's node end), with
/// each one's box ([`SsiTube::Chart`]'s `nodes`): an end is a node where
/// the node's own reading places the node within ε of it along the wall
/// ([`super::node::node_end`]) and gives the node's box
/// ([`super::node::node_box`], in the chart speeds' units). The box is
/// measured by the end span's reach, so it holds the span and covers the
/// carrier's last span; a span that reaches past what the box may be
/// measured by has the box at that most, and the chain is cut to it
/// ([`chain_hulls`]). A box the reading does not claim is halved while it
/// is wider than the seed a node is looked for in. A
/// trace reads it so, and the edge certificate at rest reads it again
/// about the edge's end vertex: nothing of it is stored but the
/// half-widths. Every other end is read as an arc's, which a node near
/// it refuses: limb 3's transverse enclosure straddles there.
fn node_ends<T: CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    wall: &super::ChartedNurbs<'_, T>,
    form: &super::residual::ImplicitForm,
    band: Band,
) -> NodeHalves {
    let Some((_, spans)) = span_hulls(pcurve) else {
        return [None, None];
    };
    let domain = wall.boxes().domain();
    let unit = wall.speeds().pad(1.0);
    let jets = wall.boxes();
    let least = super::node::NODE_END_SEED * band.escalate();
    core::array::from_fn(|end| {
        let at = pcurve_end(pcurve, &spans, end)?;
        let node = super::node::node_end(jets, form, (at, unit, domain), band)?;
        let span = if end == 0 {
            spans.first()?
        } else {
            spans.last()?
        };
        // The end span's reach from the end, in metres through each
        // axis's chart units per metre.
        let far = |(lo, hi): (f64, f64), c: f64| (c - lo).abs().max((hi - c).abs());
        let reach = (far(span.hull.u, at.0) / unit.0).max(far(span.hull.v, at.1) / unit.1);
        // A reach that is no number has no box ([`super::node::node_box`]).
        let mut reach = if reach > node.reach_cap {
            node.reach_cap
        } else {
            reach
        };
        loop {
            let half = super::node::node_box(jets, form, (&node, domain, reach), band);
            if half.is_some() {
                return half;
            }
            reach *= 0.5;
            // The negation takes a reach that is no number.
            #[allow(clippy::neg_cmp_op_on_partial_ord)]
            if !(reach > least) {
                return None;
            }
        }
    })
}

/// **The node an ℝ³ chain's end cube stands at** (C2's node end): a
/// cone's apex on the partner ([`super::enclose::apex_alone`]'s claim),
/// or a crossing tangency of the pair ([`super::crossing::tangency_in`]'s).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CubeNode {
    /// A cone's apex on the partner.
    Apex,
    /// A crossing tangency: the two surfaces tangent at a point where the
    /// section's arcs cross.
    Crossing,
    /// Where the pair may have a crossing tangency: the reading of the box
    /// about the end neither proves one nor excludes it.
    CrossingUnread,
}

/// **What an ℝ³ chain's end reads at a node** ([`cube_ends`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CubeEnd {
    /// No node stands within the band of the end: an arc's end.
    Arc,
    /// A node (C2's node end): the cube of this half-width about the
    /// carrier's end is the node's, claimed by its reading.
    Node(f64),
    /// A node whose reading claims no cube about the end, with the widest
    /// cube's half-width: the chain ends in that cube, and the one-arc
    /// proof refuses there ([`OneArcRefusal::NodeUnclaimed`]).
    Unclaimed(CubeNode, f64),
}

impl CubeEnd {
    /// The half-width of the cube the chain ends in, at a node's end.
    fn half(self) -> Option<f64> {
        match self {
            Self::Arc => None,
            Self::Node(half) | Self::Unclaimed(_, half) => Some(half),
        }
    }
}

/// **Which ends of an ℝ³ chain are nodes** (C2's node end), at a cone's
/// apex or a crossing tangency, with each one's cube
/// ([`SsiTube::Spatial`]'s `nodes`).
///
/// - **The end is at the node:** the node stands within ε of the carrier's
///   end in space ([`stands_within`]). [`NODE_END_SEED`] escalations are
///   how far a node is looked for, and measure nothing. The node is a cone
///   operand's apex where the partner's value there is decided zero in
///   metres (`SectionLimbRead::ApexOnPartner`): the apex lies on both
///   surfaces. Or, of two surfaces the tangency system reads, one of them a
///   cone or a torus, it is the pair's one tangency in the cube of that
///   reach about the end, on the partner and a node
///   ([`super::crossing::tangency_in`], `PartnerZeroRead::On`): a
///   crossing tangency, the Krawczyk zero of the pair's tangency system,
///   read at the farthest of the box it is contracted to. The box counts
///   against ε (at 1e-12 it takes 0.19 ε at unit size, and more than ε at a
///   thousand), so an end within ε of a crossing can read as an arc's. An
///   end short of such a node, or past it, by more than ε is an arc's, and
///   the tube refuses the chain at the node it stands beside. So is one
///   where an apex that reads as on the partner stands within the reach and
///   past ε, even where the pair crosses within ε of the end: a crossing
///   that near the apex is not told apart from it. Where that cube's
///   reading is not made (no zero isolated, or one whose partner value or
///   kind is not decided) the end may be at a crossing the reading cannot
///   claim, and it is [`CubeEnd::Unclaimed`], naming a crossing unread; where it
///   is decided no node (no tangency, a critical point decided off the
///   partner, a touch) or a gradient vanishes there, the end is an arc's.
/// - **The cube is the node's:** the cube about the end holds the end
///   link's hull and the node (the apex, or the box the crossing's zero
///   was contracted to), and no other point of it is a tangency of the
///   pair, the node a node, not a touch: at the apex by [`apex_alone`]; at
///   a crossing by the operator proving the tangency system's zero alone
///   over the whole cube, a node again. The cube is the march's
///   ([`node_cube_half`]) at the band's escalation, which holds every
///   state the march settled toward the node, halved while the reading
///   does not claim it and it still holds the end link: the partner's
///   gradient turns across a cube in proportion to its width over the
///   partner's radius of curvature, and near the critical cone (at the
///   apex) or two near lines (at a crossing) the claim needs a narrower
///   one. Where no cube down to the end link's own is claimed, the end is
///   [`CubeEnd::Unclaimed`], naming the node, which the tube refuses
///   ([`OneArcRefusal::NodeUnclaimed`]).
///
/// The claim is of tangency alone: it does not exclude another component
/// of the section crossing the cube clear of the node, and nothing is
/// lost by that. The cube stands for the chain's end box alone, so every
/// box beside it still counts its boundary solutions; every other
/// component is marched from its own witness, and one settled in the
/// march's cube refuses (`SsiError::SeedInNode`); and a march of such a
/// component that enters the cube ends there at the node, which its
/// listed ends do not name, so the carry's match refuses it as a desync
/// (`PairSection::matched`, whose ends and witnesses must be one
/// branch's, and `held_per_set`).
///
/// The apex is the node's closed form: the cone's gradient has no value
/// there, so no Krawczyk zero can stand for it, and the tangency system
/// reads no node in a cube that holds it, the cone's value there being
/// refused ([`super::crossing`]). A crossing is no closed form: its cube is
/// not centred on a known point but on the carrier's end, and its claim
/// is the operator's. The reading is
/// the geometry's, not the march's, as the chart chain's node ends are
/// (`node_ends`): a trace reads it so, and so does every reader of its
/// tube, the edge certificate at rest among them, which holds no march;
/// nothing of it is stored but the half-widths. An end the region cuts at
/// the node is the node's end too: the arcs meeting there are the
/// cube's. Every other end is read as an arc's, and so is one whose end
/// link the widest cube does not hold: the chain has no box there that
/// the node's cube could stand for, and the cone's own enclosure
/// refuses the box that holds its apex (a carrier read at rest along a
/// ruling into the apex).
///
/// [`stands_within`]: super::node::stands_within
/// [`NODE_END_SEED`]: super::node::NODE_END_SEED
/// [`apex_alone`]: super::enclose::apex_alone
/// [`node_cube_half`]: super::march::node_cube_half
// bounds: rung3 — M6-2, the SSI rung-3 certificate: limb 3's node end at a cone's apex or a
//   crossing tangency
fn cube_ends<T: Decide + Bounds + CertifiedEnclosure>(
    base: &CoverBase<'_, T>,
    (s1, s2): (&Surface<T>, &Surface<T>),
    (band, extent): (Band, f64),
) -> [CubeEnd; 2] {
    let seed = super::node::NODE_END_SEED * band.escalate();
    let widest = super::march::node_cube_half(band.escalate(), extent);
    if base.links.len() < 2 {
        return [CubeEnd::Arc; 2];
    }
    let far = |i: Interval, c: Interval| {
        i.ends()
            .zip(c.ends())
            .map_or(f64::NAN, |(i, c)| (c.hi() - i.lo()).max(i.hi() - c.lo()))
    };
    let reach = |b: Box3, end: Box3| {
        [(b.x, end.x), (b.y, end.y), (b.z, end.z)]
            .into_iter()
            .map(|(i, c)| far(i, c))
            .fold(0.0_f64, max_bound)
    };
    let on_partner = |partner: &Surface<T>, apex: Box3| {
        super::enclose::implicit_reach(partner, apex).is_some_and(|reach| {
            matches!(
                crate::dihedral::decide_magnitude(
                    SectionLimbRead::ApexOnPartner,
                    Margin::of(reach),
                    band,
                ),
                Ok(geom_core::k_stats::Magnitude::Zero)
            )
        })
    };
    let crossings = [s1, s2].iter().all(|s| super::crossing::has_form(*s))
        && [s1, s2]
            .iter()
            .any(|s| matches!(s, Surface::Cone(_) | Surface::Torus { .. }));
    let crossing = |cube: Box3| super::crossing::tangency_in(s1, s2, cube, band);
    core::array::from_fn(|k| {
        let Some((link, end)) = base.end(k) else {
            return CubeEnd::Arc;
        };
        let apex = [(s1, s2), (s2, s1)]
            .into_iter()
            .find_map(|(cone, partner)| {
                let apex = super::enclose::cone_apex(cone)?;
                let apex = Box3::between(apex, apex);
                (reach(apex, end) <= seed && on_partner(partner, apex))
                    .then_some((cone, partner, apex))
            });
        // The apex is a node of the pair, so past ε the end is an arc's,
        // and the crossing's reading is not asked. The pair may have a
        // crossing within ε of the end as well, its partner tangent to
        // the cone as near the apex as this: at that distance the apex
        // reads as on the partner and the two are not told apart.
        if apex.is_some_and(|(_, _, apex)| !super::node::stands_within(apex, end, band)) {
            return CubeEnd::Arc;
        }
        // The node and what its cube must hold: the apex, or the box the
        // crossing's zero was contracted to.
        let (node, held) = match apex {
            Some((_, _, apex)) => (CubeNode::Apex, Some(apex)),
            None if !crossings => return CubeEnd::Arc,
            None => {
                use super::crossing::{CrossingRefusal as R, Reading};
                match crossing(end.pad(seed)) {
                    Reading::Node(zero) if super::node::stands_within(zero, end, band) => {
                        (CubeNode::Crossing, Some(zero))
                    }
                    Reading::Refused(R::NotIsolated | R::PartnerUndecided | R::KindUndecided) => {
                        (CubeNode::CrossingUnread, None)
                    }
                    Reading::Node(_)
                    | Reading::Touch
                    | Reading::Refused(R::NoForm | R::NoGradient | R::NoTangency | R::OffPartner) =>
                    {
                        return CubeEnd::Arc;
                    }
                }
            }
        };
        let claims = |cube: Box3| match apex {
            Some((cone, partner, _)) => super::enclose::apex_alone(cone, partner, cube),
            None => matches!(crossing(cube), super::crossing::Reading::Node(_)),
        };
        if !(reach(link.raw, end) > 0.0 && link.raw.contained_in(end.pad(widest))) {
            return CubeEnd::Arc;
        }
        let Some(held) = held else {
            return CubeEnd::Unclaimed(node, widest);
        };
        let mut half = widest;
        loop {
            let cube = end.pad(half);
            if !(link.raw.contained_in(cube) && held.contained_in(cube)) {
                return CubeEnd::Unclaimed(node, widest);
            }
            if claims(cube) {
                return CubeEnd::Node(half);
            }
            half *= 0.5;
        }
    })
}

/// Whether `cause` is limb 3's escalation of a transversality enclosure
/// it could not decide (`SectionLimbRead::TubeTransversalityStraddle`, `SectionLimbRead::TubeTransversalityStraddleEnd`): the
/// tube's failure to read the crossing, which a consumer reads as it
/// reads a decided sliver, rather than an in-band clearance.
#[must_use]
pub fn tube_enclosure_undecided(cause: &Indeterminate) -> bool {
    matches!(
        cause.decided::<SectionLimbRead>(),
        Some(
            SectionLimbRead::TubeTransversalityStraddle
                | SectionLimbRead::TubeTransversalityStraddleEnd
        )
    )
}

/// Limb 3's verdict on the chosen rung, one rule for every enclosure:
/// its near end past the band passes, and is what this answers; the
/// whole enclosure inside the
/// zero band refuses as a sliver; anything else escalates.
///
/// A [`Clearance::Clear`]'s near end is interval arithmetic's zero-free
/// lower bound (`f64`, C9) and `arm` the caller's scalar, so the trilean
/// classifies the bound levered at it ([`Margin::bound_levered`]). Where it does
/// not pass, it escalates in the band as an in-band clearance does, or,
/// decided zero, the enclosure's far end decides the rest. A
/// [`Clearance::Straddles`] decides both its ends. Two ends that agree
/// on zero refuse as a sliver ([`SsiError::TubeStraddles`]), whose
/// reporting margin is the enclosure's upper end. Two ends on either
/// side of the band escalate with the enclosure as their margin
/// (`SectionLimbRead::TubeTransversalityStraddle`), and an end inside the escalation band escalates
/// on that end (`SectionLimbRead::TubeTransversalityStraddleEnd`), its margin that end's value: a
/// straddle's lower end reads there as a negative value (`−5e-9` for
/// `[−5e-9, 0.5]` in the band `(1e-9, 1e-8)`). No end is refused as
/// negative: a clearance is never negative, and a straddle's lower end
/// decided negative only straddles. An unbounded end is decided on its
/// own value at `f64` (see `end` below), so an enclosure reaching
/// infinity escalates carrying itself at every scalar.
fn tube_transversality<T: Decide>(
    clearance: Clearance,
    arm: T,
    (boxes, stop): (u32, Option<CoverStop>),
    band: Band,
) -> Result<f64, SsiError> {
    // Unsourced lever: `SsiDomain::extent`, a feature extent the caller names as a plain number, not read from geometry.
    let arm = geom_core::Lever::unsourced(arm);
    // An unbounded end (the chart margin's straddle where the stretch
    // has no positive lower bound) lies past the band whatever the arm,
    // so it is decided on its own value at `f64`: at `Interval` the
    // product `arm · ∞` is poisoned, and would escalate as a fault
    // rather than carry the enclosure as every other scalar does.
    let end = |x: f64| {
        if x.is_infinite() {
            decide_reported(
                SectionLimbRead::TubeTransversalityStraddleEnd,
                Margin::<f64>::of(x),
                band,
            )
        } else {
            decide_reported(
                SectionLimbRead::TubeTransversalityStraddleEnd,
                Margin::bound_levered(x, arm),
                band,
            )
        }
        .map_err(Escalation::erased)
    };
    let ends = |lower: Result<Decided, _>, upper: Result<Decided, _>| match (lower, upper) {
        (Err(cause), _) | (_, Err(cause)) => BandVerdict::Undecided(cause),
        // The lower end is never positive nor the upper negative, so
        // the two agree only on zero.
        (Ok(lower), Ok(upper)) => match crate::recourse::Refused::of(upper, band) {
            Some(verdict) if lower.sign == upper.sign => BandVerdict::Refused(verdict),
            _ => BandVerdict::Undecided(
                straddle(
                    SectionLimbRead::TubeTransversalityStraddle,
                    lower,
                    upper,
                    band,
                )
                .erased(),
            ),
        },
    };
    let verdict = match clearance {
        Clearance::Clear(i) => {
            let clearance = certified_lo(i);
            let transversality = Margin::bound_levered(clearance, arm);
            match decide_reported(SectionLimbRead::TubeTransversality, transversality, band) {
                Ok(near) if near.sign == Sign::Positive => return Ok(clearance),
                Ok(near) => ends(Ok(near), end(certified_hi(i))),
                Err(cause) => BandVerdict::Undecided(cause.erased()),
            }
        }
        Clearance::Straddles(i) => ends(end(certified_lo(i)), end(certified_hi(i))),
    };
    Err(match verdict {
        BandVerdict::Refused(verdict) => SsiError::TubeStraddles {
            verdict,
            boxes,
            stop,
        },
        BandVerdict::Undecided(cause) => SsiError::CertificateEscalated {
            limb: SsiLimb::Tube,
            cause,
        },
    })
}

#[cfg(test)]
mod tests {
    use geom_core::scalar_map::Included as _;
    std::thread_local! {
        /// Chart-lane tube probes run on this thread (one per rung).
        pub(super) static CHART_PROBES: core::cell::Cell<usize> =
            const { core::cell::Cell::new(0) };
        /// Chart ladders re-run over a window per span on this thread
        /// ([`super::chart_ladder`]).
        pub(super) static LADDER_FALLBACKS: core::cell::Cell<usize> =
            const { core::cell::Cell::new(0) };
    }

    /// **An accounting's tube is one that proved, within a hundredth of the
    /// widest that does** ([`super::widest_between`]): 1.7 rungs where every
    /// radius to 1.7 proves, and the rung itself where nothing wider does.
    ///
    /// Red against a radius returned that did not prove, and against the
    /// search ending three halvings sooner.
    #[test]
    fn an_accountings_tube_is_the_widest_that_proved() {
        let got = super::widest_between(0.25, |r| r <= 0.425);
        assert!((0.4225..=0.425).contains(&got), "{got}");
        assert_eq!(
            super::widest_between(0.25, |_| false).to_bits(),
            0.25f64.to_bits()
        );
    }

    /// **A two-chart chain's runs are of a length, whatever the spans are**
    /// ([`super::runs_of_a_length`]): round a thin loop, 128 spans on its
    /// first sixteenth and 64 on the rest, no run spans a third of the
    /// loop's extent in either direction of either chart, and the runs are
    /// the chain's sixteen or fewer, in order.
    ///
    /// Red against runs of a count, twelve spans each: one is a sixth of the
    /// loop long, half its extent. Red against the coordinates measured in
    /// their own units: the loop is a hundredth as high as it is long, and
    /// the run round each tip then holds the whole height.
    #[test]
    fn a_two_chart_chains_runs_are_of_a_length() {
        let turn = core::f64::consts::TAU;
        let at: Vec<f64> = (0..=128)
            .map(|i| f64::from(i) / 128.0 / 16.0)
            .chain((1..=64).map(|i| 1.0 / 16.0 + f64::from(i) / 64.0 * 15.0 / 16.0))
            .collect();
        let spans: Vec<_> = at
            .windows(2)
            .map(|w| {
                let side = |f: &dyn Fn(f64) -> f64| {
                    let (a, b) = (f(w[0] * turn), f(w[1] * turn));
                    (a.min(b), a.max(b))
                };
                let (u, v) = (side(&f64::cos), side(&|t| 0.01 * t.sin()));
                (crate::ssi::four::Box4([u, v, v, u]), (w[0], w[1]))
            })
            .collect();
        let runs = super::runs_of_a_length(&spans);
        assert!(runs.windows(2).all(|r| r[0] <= r[1]), "in order: {runs:?}");
        assert!(runs[runs.len() - 1] < super::PAIR_TUBE_BOXES, "{runs:?}");
        for run in 0..super::PAIR_TUBE_BOXES {
            for (c, whole) in [2.0, 0.02, 0.02, 2.0].into_iter().enumerate() {
                let held = || {
                    (0..spans.len())
                        .filter(|&i| runs[i] == run)
                        .map(|i| spans[i].0.0[c])
                };
                let (lo, hi) = held()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b)| {
                        (lo.min(a), hi.max(b))
                    });
                assert!(
                    hi - lo <= whole / 3.0,
                    "run {run} holds {} of {whole}",
                    hi - lo
                );
            }
        }
    }

    /// **A two-chart chain's boxes hold their runs whole**
    /// ([`super::pair_tube_windows`]): on the pcurves of a thin loop, straight
    /// between 193 points that stand sixteen times closer on its first
    /// sixteenth, the boxes are sixteen or fewer, their parameter ranges meet
    /// end to end over the whole curve, each holds both pcurves' points over
    /// its range, and none is a third of the loop wide.
    ///
    /// Red against a run's box made of its first span alone, and against runs
    /// of a count at the call.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_two_chart_chains_boxes_hold_their_runs_whole() {
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;

        let at: Vec<f64> = (0..=128)
            .map(|i| f64::from(i) / 128.0 / 16.0)
            .chain((1..=64).map(|i| 1.0 / 16.0 + f64::from(i) / 64.0 * 15.0 / 16.0))
            .collect();
        let point = |t: f64| {
            let turn = core::f64::consts::TAU * t;
            (turn.cos(), 0.01 * turn.sin())
        };
        let knots: Vec<f64> = core::iter::once(0.0)
            .chain(at.iter().copied())
            .chain(core::iter::once(1.0))
            .collect();
        let pcurve = |place: &dyn Fn((f64, f64)) -> Point2<f64>| {
            let control: Vec<_> = at.iter().map(|&t| place(point(t))).collect();
            let weights = vec![1.0; control.len()];
            NurbsCurve2::new(
                KnotVector::clamped(knots.clone(), 1).unwrap(),
                control,
                weights,
            )
            .unwrap()
        };
        let (pa, pb) = (
            pcurve(&|(x, y)| Point2::new(x, y)),
            pcurve(&|(x, y)| Point2::new(y, x)),
        );
        let chain = super::pair_tube_windows((&pa, &pb), ((0.0, 0.0), (0.0, 0.0))).unwrap();
        assert!(chain.len() <= super::PAIR_TUBE_BOXES, "{}", chain.len());
        assert!(chain[0].1.0 == 0.0 && chain[chain.len() - 1].1.1 == 1.0);
        assert!(chain.windows(2).all(|w| w[0].1.1 == w[1].1.0));
        for (held, (from, to)) in &chain {
            for &t in at.iter().filter(|t| (*from..=*to).contains(*t)) {
                let (x, y) = point(t);
                assert!(
                    held.holds(&[x, y, y, x]),
                    "{held:?} over [{from}, {to}] leaves out the point at {t}"
                );
            }
            for (side, whole) in held.0.iter().zip([2.0, 0.02, 0.02, 2.0]) {
                assert!(side.1 - side.0 <= whole / 3.0, "{held:?} of {whole}");
            }
        }
    }

    /// **The accounting's wider tube is one that limb 3 proves**
    /// ([`super::wider_chain`]): of the circle that a unit ball and a rod of
    /// radius 0.3 through it meet in, at the certificate's own radius, the
    /// chain is wider than that and proves again at the radius it was built
    /// at; twice the certificate's does not prove.
    ///
    /// Red against twice the proved radius taken unread.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    fn an_accountings_wider_tube_is_proved_at_its_own_radius() {
        use geom_core::Band;

        use crate::ssi::{SsiTube, tests_of_two_loops};

        let ([ball, rod], search, branches) = tests_of_two_loops();
        let band = Band::new(1e-6, 1e-5).unwrap();
        for branch in &branches {
            let SsiTube::Spatial { radius, nodes, .. } = branch.certificate().tube else {
                panic!("an ℝ³ branch's tube");
            };
            let net = branch.locus().net();
            let (wide, chain) =
                super::wider_chain(&net, (&ball, &rod), (search.cube(), band), (radius, nodes))
                    .expect("a wider tube");
            let (t0, t1) = net.domain();
            let ends = [t0, t1].map(|t| super::Box3::between(net.eval(t), net.eval(t)));
            let base = super::CoverBase::of(&net);
            let proves = |radius| {
                let cubes = [super::CubeEnd::Arc, super::CubeEnd::Arc];
                let read = (Some(search.cube()), ends, band.zero());
                super::probe_tube_analytic(&base, (&ball, &rod), (radius, cubes), read)
                    .is_some_and(|(rung, _)| rung.proved())
            };
            assert!(wide > radius && proves(wide), "{radius} to {wide}");
            assert!(!proves(2.0 * radius), "twice {radius} proves too");
            assert_eq!(
                chain.len(),
                base.at((&ball, &rod), wide, nodes).padded.len()
            );
        }
    }

    /// A synthetic limb-2 hull over `[0, 1]` with its `cuts` added, every
    /// span bounded by `sup` and no break value certified.
    fn flat_hull(cuts: &[f64], sup: f64) -> super::Hull {
        let breaks: Vec<f64> = core::iter::once(0.0)
            .chain(cuts.iter().copied())
            .chain(core::iter::once(1.0))
            .collect();
        let spans = vec![sup; breaks.len() - 1];
        super::Hull {
            sup,
            floors: vec![0.0; breaks.len()],
            work: spans.len(),
            breaks,
            spans,
            data: (),
        }
    }

    /// **A wall image's miss and standoff readings are read off the log**
    /// (ledger rows F56 and F57): decided zero, in the band, past it and
    /// as no number, neither leaves a verdict or an escalation on the
    /// enclosing log, and each still answers as its doc says: the miss
    /// names the refusal by the reading (`CertificateLimb` where it
    /// decides, `CertificateEscalated` in the band); the standoff passes
    /// a foot the band holds, in the band included, and refuses one past
    /// it or no number. Red where either reads on a logged door.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, assertion: the row reads the log a reading leaves, held as a value"
    )]
    fn a_wall_images_miss_and_standoff_readings_are_off_the_log() {
        use super::{SsiError, SsiLimb, image_miss, off_wall};
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        for (x, miss_decides, passes) in [
            (0.0, true, true),
            (in_band, false, true),
            (10.0 * band.escalate(), true, false),
            (f64::NAN, false, false),
        ] {
            let ((miss, off), log) =
                geom_core::k_stats::detached(|| (image_miss(x, band), off_wall(x, band)));
            let log = log.recorded();
            assert!(
                log.verdicts.is_empty() && log.escalations.is_empty(),
                "{x:e}: the readings leave {:?} and {:?} on the log",
                log.verdicts,
                log.escalations
            );
            match miss {
                SsiError::CertificateLimb {
                    limb: SsiLimb::ImageMiss,
                    ..
                } => assert!(miss_decides, "{x:e}: the miss decided"),
                SsiError::CertificateEscalated {
                    limb: SsiLimb::ImageMiss,
                    ..
                } => assert!(!miss_decides, "{x:e}: the miss read in the band"),
                other => panic!("{x:e}: the miss names {other:?}"),
            }
            assert_eq!(off.is_none(), passes, "{x:e}: the standoff reads {off:?}");
        }
    }

    /// Runs [`super::subdivide`] with round `k`'s hull bounded by
    /// `bound(k)`, returning the bound it stopped on, how many hulls it
    /// built and the stop that ended the rounds.
    #[allow(clippy::panic)]
    fn subdivided(bound: impl Fn(usize) -> f64) -> (f64, usize, crate::BoundStop) {
        use super::{Subdivided, subdivide};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap_or_else(|e| panic!("{e}"));
        let calls = core::cell::Cell::new(0);
        let hull = |cuts: &[f64]| {
            let k = calls.get();
            calls.set(k + 1);
            Ok::<_, ()>(flat_hull(cuts, bound(k)))
        };
        match subdivide(hull, band) {
            Ok(Subdivided::Bound(h, stop)) => (h.sup, calls.get(), stop),
            Ok(Subdivided::Value { .. }) => panic!("no break value is certified"),
            Err(()) => panic!("the synthetic hull does not refuse"),
        }
    }

    /// **The subdivision stalls on the second round that does not lower
    /// the lowest bound,** reads the limb on that lowest bound and says
    /// the stall ended it: round 1 rises, round 2 recovers part of the
    /// way, and round 3, which would clear, is never built. A bound that
    /// never moves stalls on its third hull, far inside the work budget;
    /// a hull that clears says so.
    #[test]
    fn the_subdivision_stalls_on_two_idle_rounds_against_the_lowest_bound() {
        use crate::BoundStop::{Cleared, Stall};
        assert_eq!(subdivided(|k| [1.0, 2.0, 1.5, 1e-12][k]), (1.0, 3, Stall));
        // One idle round is let pass.
        assert_eq!(
            subdivided(|k| [1.0, 2.0, 0.5, 1e-12][k]),
            (1e-12, 4, Cleared)
        );
        assert_eq!(subdivided(|_| 0.8), (0.8, 3, Stall), "a flat bound stalls");
    }

    /// **Unbounded hulls are not idle,** so a run of them halves on
    /// until a work bound stops it, reads the first hull's `+∞`, and says
    /// the work ended it.
    /// Every span is halved each round, so round `k` recomputes `2^k`
    /// spans: rounds 0 to 10 add 1023 cuts, round 10 is held to the one
    /// cut [`super::SSI_HULL_CUTS`] has left, and round 11 has none, so
    /// the run builds 12 hulls and recomputes 3072 spans, under
    /// [`super::SSI_HULL_WORK`].
    #[test]
    fn a_run_of_unbounded_hulls_halves_until_the_cuts_are_spent() {
        assert_eq!(
            subdivided(|_| f64::INFINITY),
            (f64::INFINITY, 12, crate::BoundStop::Work)
        );
    }

    /// **Limb 3's construction site carries the verdict and the margin
    /// it classified.** An enclosure wholly inside the zero band refuses
    /// `Zero` with the reporting margin the classifier saw on its upper
    /// end — a point at `f64`, a point enclosure at `Interval` — and one
    /// whose near end clears passes. `Negative` has no row: the
    /// clearance is never negative and the arm is positive.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn the_tube_site_carries_its_verdict_and_margin() {
        use super::{Clearance, SsiError, tube_transversality};
        use crate::recourse::{Classified, Refused};
        use geom_core::interval::certification::Certification;
        use geom_core::{Band, Interval, MarginDiag};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let verdict = |got: Result<(), SsiError>| match got {
            Err(SsiError::TubeStraddles {
                verdict,
                boxes: 4,
                stop: None,
            }) => Some(verdict),
            Ok(()) => None,
            Err(other) => panic!("not the tube's refusal: {other}"),
        };
        let zero = |margin| {
            Some(Refused::Zero(Classified {
                margin,
                band,
                predicate: super::SectionLimbRead::TubeTransversalityStraddleEnd.erased(),
            }))
        };
        let clear = |lo, hi| Clearance::Clear(Interval::from_bounds(lo, hi));
        let sliver = Clearance::Straddles(Interval::from_bounds(-1e-10, 2.5e-10));
        for (clearance, arm, levered) in [
            (clear(5e-10, 5e-10), 1.0, Some(5e-10)),
            (clear(1e-10, 2.5e-10), 2.0, Some(5e-10)),
            (sliver, 2.0, Some(5e-10)),
            (clear(1e-6, 0.5), 1.0, None),
        ] {
            let at_f64 = tube_transversality(clearance, arm, (4, None), band);
            assert_eq!(
                verdict(at_f64.map(|_| ())),
                levered.and_then(|m| zero(MarginDiag::value(m))),
                "f64: {clearance:?} at {arm}"
            );
            let at_interval = tube_transversality(clearance, Interval::point(arm), (4, None), band);
            assert_eq!(
                verdict(at_interval.map(|_| ())),
                levered.and_then(|m| zero(MarginDiag::enclosure(m, m))),
                "Interval: {clearance:?} at {arm}"
            );
        }
    }

    /// **An enclosure that does not clear the band but reaches past it
    /// escalates as the tube's failure to read the crossing**, whichever
    /// shape it has: a zero-free one whose near end is decided zero
    /// escalates with the enclosure as its margin, as a straddle across
    /// the band does (`SectionLimbRead::TubeTransversalityStraddle`), and one with an end
    /// inside the escalation band escalates on that end
    /// (`SectionLimbRead::TubeTransversalityStraddleEnd`). Each reads as
    /// [`SsiError::tube_enclosure_undecided`]. An in-band clearance's near
    /// end escalates under the tube's own name, and does not. Red on a
    /// zero-free enclosure decided by its near end alone, which refused
    /// `[5e-10, 0.5]` as a sliver.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn an_enclosure_reaching_past_the_band_escalates_whatever_its_shape() {
        use super::{Clearance, SsiError, tube_transversality};
        use crate::ssi::SsiLimb;
        use geom_core::{Band, Interval, MarginDiag};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let clear = |lo, hi| Clearance::Clear(Interval::from_bounds(lo, hi));
        let straddle = |lo, hi| Clearance::Straddles(Interval::from_bounds(lo, hi));
        for (clearance, predicate, margin, undecided) in [
            (
                clear(5e-10, 0.5),
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddle.erased(),
                Some(MarginDiag::enclosure(5e-10, 0.5)),
                true,
            ),
            (
                straddle(-0.5, 0.5),
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddle.erased(),
                Some(MarginDiag::enclosure(-0.5, 0.5)),
                true,
            ),
            (
                straddle(-1e-10, 5e-9),
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddleEnd.erased(),
                Some(MarginDiag::value(5e-9)),
                true,
            ),
            (
                straddle(-5e-9, 0.5),
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddleEnd.erased(),
                Some(MarginDiag::value(-5e-9)),
                true,
            ),
            (
                clear(5e-10, 5e-9),
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddleEnd.erased(),
                None,
                true,
            ),
            (
                clear(5e-9, 0.5),
                crate::ssi::certify::SectionLimbRead::TubeTransversality.erased(),
                None,
                false,
            ),
        ] {
            let got = tube_transversality(clearance, 1.0, (4, None), band);
            let Err(
                ref e @ SsiError::CertificateEscalated {
                    limb: SsiLimb::Tube,
                    ref cause,
                },
            ) = got
            else {
                panic!("{clearance:?}: not the tube's escalation: {got:?}");
            };
            assert_eq!(cause.predicate, predicate, "{clearance:?}");
            if let Some(margin) = margin {
                assert_eq!(cause.margin, margin, "{clearance:?}");
            }
            assert!(!cause.terminal_sliver, "{clearance:?}");
            assert_eq!(e.tube_enclosure_undecided(), undecided, "{clearance:?}");
        }
    }

    /// **An unbounded enclosure carries itself at every scalar.** The
    /// chart margin reads a straddle as `(−∞, ∞)` where the stretch has
    /// no positive lower bound, and a clearance as `[lo, ∞)`; each
    /// escalates as a straddle with the enclosure as its margin at
    /// `Interval` as at `f64`. Red on an end levered at `Interval`, whose
    /// `arm · ∞` is poisoned and escalated as `MarginDiag(Invalid)` under
    /// `SectionLimbRead::TubeTransversalityStraddleEnd`, a fault rather than the enclosure.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn an_unbounded_enclosure_carries_itself_at_the_interval_scalar() {
        use super::{Clearance, SsiError, tube_transversality};
        use crate::ssi::SsiLimb;
        use geom_core::{Band, Interval, MarginDiag};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let inf = f64::INFINITY;
        for (clearance, lo) in [
            (Clearance::Straddles(Interval::from_bounds(-inf, inf)), -inf),
            (Clearance::Clear(Interval::from_bounds(5e-10, inf)), 5e-10),
        ] {
            let cause = |got: Result<(), SsiError>, scalar: &str| match got {
                Err(SsiError::CertificateEscalated {
                    limb: SsiLimb::Tube,
                    cause,
                }) => cause,
                other => panic!("{scalar}: {clearance:?}: not the tube's escalation: {other:?}"),
            };
            let at_f64 = cause(
                tube_transversality(clearance, 1.0, (4, None), band).map(|_| ()),
                "f64",
            );
            let at_interval = cause(
                tube_transversality(clearance, Interval::from_bounds(1.0, 1.0), (4, None), band)
                    .map(|_| ()),
                "Interval",
            );
            assert_eq!(at_interval, at_f64, "{clearance:?}");
            assert_eq!(
                at_interval.predicate,
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddle.erased(),
                "{clearance:?}"
            );
            assert_eq!(
                at_interval.margin,
                MarginDiag::enclosure(lo, inf),
                "{clearance:?}"
            );
        }
    }

    /// **The mignitude refuses a refusal that carries real endpoints.**
    /// `zero_free_lower_bound` lives in `ssi::enclose`, a certification
    /// file with no `Real` in scope, and refuses by `!is_certified()`;
    /// this quotient (`Trv`, a strictly positive lower end) is the value
    /// an `is_poison` check would read as a sound bracket, handing its
    /// lower end back as a certified margin. The row pins that the
    /// transversality margin this file reads is `0.0` on it.
    #[test]
    fn the_mignitude_refuses_a_refusal_with_real_endpoints() {
        use super::zero_free_lower_bound;
        use geom_core::Interval;
        let q = Interval::from_bounds(1.0, 2.0) / Interval::from_bounds(0.0, 1.0);
        assert!(!q.is_certified(), "the fixture is a refusal: {q:?}");
        assert!(
            geom_core::test_support::RawEnds::lo(q) > 0.0,
            "with a positive lower end: {q:?}"
        );
        assert_eq!(zero_free_lower_bound(q), 0.0, "{q:?}");
    }

    /// **The tube ladder's floor is the run band's own ε, exactly.**
    ///
    /// A degradation row, not a violation row. Every other statement
    /// about a uniqueness tube — that it has positive headroom, that it
    /// covers ≥ 1 box, that the accounting terminated — gets *easier*
    /// as the floor drops, so none of them can see the failure this one
    /// is for: a ladder floored at a tolerance finer than the run's
    /// certifies a THINNER tube on a pair where the honest answer is
    /// [`SsiError::CertificateLimb`] on limb 3. The uniqueness theorem
    /// shipped under the same `SsiCertificate` type is then weaker than
    /// the band it is stated in, and nothing else goes red.
    #[allow(clippy::unwrap_used, clippy::panic)]
    #[test]
    fn the_tube_ladders_floor_is_the_run_bands_own_epsilon() {
        use super::{SSI_TUBE_RADIUS, SSI_TUBE_RADIUS_MAX, tube_ladder};
        use geom_core::Band;

        for zero in [1.0e-3_f64, 1.0e-6, 1.0e-9, 1.0e-12] {
            // The escalate edge is arbitrary here: `tube_ladder` reads
            // `band.zero()` and nothing else, so this row is a statement
            // about the coincidence threshold alone. Any value above
            // `zero` satisfies `Band::new`'s `zero < escalate`; it is
            // deliberately NOT the run's K·zero, which would read as a
            // second quantity the ladder consults.
            let band = Band::new(zero, 2.0 * zero).unwrap();
            let floor = SSI_TUBE_RADIUS * zero;
            // An extent chosen so the floor BINDS: the ladder's last
            // possible rung is below it, so the row is about where the
            // ladder stops rather than about it running out of rungs.
            let extent = 1.0e6 * zero;
            let rungs: Vec<f64> = tube_ladder(extent, band).collect();
            assert!(
                !rungs.is_empty(),
                "the ladder must offer a rung at {zero:e}"
            );
            assert!(
                rungs.iter().all(|r| *r >= floor),
                "a rung below the run band's floor {floor:e}: {rungs:?}"
            );
            let last = *rungs.last().unwrap();
            assert!(
                last * 0.5 < floor,
                "the ladder stopped at {last:e} m with room above the floor {floor:e} m \
                 — it is floored at some other tolerance"
            );
            // An extent whose WIDEST rung is already under the floor
            // offers nothing at all: limb 3 refuses rather than proving
            // one-arc-ness over a tube thinner than the carrier's own
            // certified residual.
            assert!(
                tube_ladder(floor, band).next().is_none(),
                "a tube at the floor's own scale must not be certifiable"
            );
            assert!(
                (rungs[0] - SSI_TUBE_RADIUS_MAX * extent).abs() <= f64::EPSILON * extent,
                "the widest rung is the named fraction of the extent"
            );
        }
    }

    /// The chart tube's plane-normal crossing, at the `Interval` scalar.
    ///
    /// The three components of the plane normal enter certification arithmetic through
    /// their own brackets, and at `Interval` a bracket can be sound and
    /// still inadmissible: `sqrt([−1, 4]) + 1` is `[1, 3]` with decoration
    /// `Trv`. The crossing caps that decoration at `Trv`, so a normal
    /// that cannot certify is refused at the crossing — otherwise the
    /// transversality margin is a positive number computed from a plane
    /// equation that was never evaluated where it was asked for.
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    mod normal_crossing_tests {
        use geom::NurbsCurve2;
        use geom::NurbsSurface;
        use geom_core::spline::KnotVector;
        use geom_core::{Interval, Point2, Point3, Real, Vec3};

        use super::super::{ChainRead, probe_tube_chart};
        use crate::ssi::enclose::{Box3, NurbsBoxes};
        use crate::ssi::{SsiError, TubeDegeneracy};

        fn iv(x: f64) -> Interval {
            Interval::from_f64(x)
        }

        /// [`u_line`]'s carrier ends on [`unit_patch`], and a band.
        fn at_ends() -> ([Box3; 2], geom_core::Band) {
            let at = |u: f64| Box3 {
                x: Interval::from_bounds(u, u),
                y: Interval::from_bounds(0.5, 0.5),
                z: Interval::from_bounds(0.0, 0.0),
            };
            (
                [at(0.1), at(0.9)],
                geom_core::Band::new(1e-9, 1e-8).expect("a valid band"),
            )
        }

        /// A point of the plane through [`u_line`]'s image on the unit
        /// patch, so a normal along `y` cuts the patch in that line.
        fn on_line() -> Point3<Interval> {
            Point3::new(iv(0.0), iv(0.5), iv(0.0))
        }

        /// The plane through `origin` normal to `normal`, by its form, the
        /// one way limb 3 reads a partner ([`crate::ssi::certify::chart_partner_form`]).
        fn plane_at(
            origin: Point3<Interval>,
            normal: Vec3<Interval>,
        ) -> crate::ssi::residual::ImplicitForm {
            let u_ref = if geom_core::test_support::RawEnds::hi(normal.x).abs() < 0.5 {
                Vec3::new(iv(1.0), iv(0.0), iv(0.0))
            } else {
                Vec3::new(iv(0.0), iv(1.0), iv(0.0))
            };
            crate::ssi::certify::chart_partner_form(&geom::Surface::Plane {
                frame: geom::Frame::new(origin, normal, u_ref),
            })
            .expect("an exact plane has a form")
        }

        /// A domain violation whose bracket is finite AND strictly positive,
        /// so the margin it produces is zero-free: the laundered answer is a
        /// *usable* certificate, not an obvious refusal.
        fn trv_pos() -> Interval {
            Interval::from_bounds(-1.0, 4.0).sqrt() + iv(1.0)
        }

        fn linear_kv() -> KnotVector {
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("valid knots")
        }

        /// `S(u, v) = (u, v, 0)` — a bilinear patch with `S_u = (1, 0, 0)`
        /// and `S_v = (0, 1, 0)`, so `∇φ = (n·S_u, n·S_v) = (n.x, n.y)`.
        fn unit_patch() -> NurbsSurface<Interval> {
            NurbsSurface::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![
                    Point3::new(iv(0.0), iv(0.0), iv(0.0)),
                    Point3::new(iv(0.0), iv(1.0), iv(0.0)),
                    Point3::new(iv(1.0), iv(0.0), iv(0.0)),
                    Point3::new(iv(1.0), iv(1.0), iv(0.0)),
                ],
                vec![geom_core::Real::one(); 4],
            )
            .expect("valid patch")
        }

        /// A `u`-aligned pcurve, so the transverse chart direction is `e_v`
        /// and the margin reads `n.y` alone.
        fn u_line() -> NurbsCurve2<Interval> {
            NurbsCurve2::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![Point2::new(iv(0.1), iv(0.5)), Point2::new(iv(0.9), iv(0.5))],
                vec![geom_core::Real::one(); 2],
            )
            .expect("valid pcurve")
        }

        /// The control: a certified normal produces the margin the geometry
        /// implies, so the refusal row below is pinning a decoration read
        /// and not a probe that fails on everything.
        #[test]
        fn a_certified_normal_produces_its_margin() {
            let normal = Vec3::new(iv(0.0), iv(2.0), iv(0.0));
            let probe = probe_tube_chart(
                &u_line(),
                &NurbsBoxes::new(&unit_patch()),
                &plane_at(on_line(), normal),
                (
                    0.0,
                    (0.01, 0.01),
                    [None, None],
                    crate::ssi::ChartLayout::Runs,
                ),
                at_ends(),
                ChainRead::Whole,
            )
            .expect("the unit patch's chart is not degenerate")
            .expect("the probe must reach a verdict");
            assert!(
                probe
                    .clearance
                    .and_then(crate::ssi::enclose::Clearance::clear)
                    .is_some(),
                "certified normal gave clearance {:?}",
                probe.clearance
            );
            assert!(probe.boxes > 0, "no span was probed: the row is vacuous");
            assert_eq!(
                probe.one_arc,
                Some(Ok(())),
                "the window holds the line and nothing else"
            );
        }

        /// The row S41 is about: the same geometry with the *same endpoints*
        /// on `n.y`, differing only in the decoration, must not certify.
        /// Limb 3 reads the plane through its form alone, so the door is
        /// the form's ([`crate::ssi::certify::chart_partner_form`]): a normal whose
        /// enclosure left its domain is refused there, a widened one as
        /// much as one exact to its endpoints, before any rung reads it.
        #[test]
        fn a_violated_normal_cannot_certify() {
            let n = trv_pos();
            assert_eq!(
                (
                    geom_core::test_support::RawEnds::lo(n),
                    geom_core::test_support::RawEnds::hi(n)
                ),
                (1.0, 3.0),
                "fixture drifted"
            );
            assert!(
                geom_core::CertifiedEnclosure::certified_bracket(n).is_none(),
                "fixture drifted: it certifies"
            );
            // A violation whose endpoints are one exact value.
            let point = Interval::from_bounds(-1.0, 0.0).sqrt() + iv(2.0);
            assert_eq!(
                (
                    geom_core::test_support::RawEnds::lo(point),
                    geom_core::test_support::RawEnds::hi(point)
                ),
                (2.0, 2.0),
                "fixture drifted"
            );
            assert!(
                geom_core::CertifiedEnclosure::certified_bracket(point).is_none(),
                "fixture drifted: it certifies"
            );
            for n in [n, point] {
                let plane = geom::Surface::Plane {
                    frame: geom::Frame::new(
                        on_line(),
                        Vec3::new(iv(0.0), n, iv(0.0)),
                        Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
                    ),
                };
                let got = crate::ssi::certify::chart_partner_form(&plane);
                assert!(
                    matches!(
                        got,
                        Err(SsiError::UnsupportedCertificate { what })
                            if what == crate::ssi::certify::CHART_TUBE_PARTNER_INEXACT
                    ),
                    "a domain-violated plane normal [{}, {}] was given a form: the chart \
                     tube would certify uniqueness from a plane equation clamped out of \
                     its own domain",
                    geom_core::test_support::RawEnds::lo(n),
                    geom_core::test_support::RawEnds::hi(n)
                );
            }
        }

        /// **Limb 3 refuses a domain-violated plane before any rung.** The
        /// same plane, its normal's `y` a domain violation whose endpoints
        /// are one exact value, handed to the certificate as the unit
        /// patch's partner with the `u`-aligned pcurve, limb 3 alone
        /// asked: the certificate refuses it as a partner not exact at its
        /// scalar, the door [`crate::ssi::certify::chart_partner_form`]
        /// guards. Red against limb 3 reading the partner's scalars by
        /// their endpoints alone.
        #[test]
        fn limb_three_refuses_a_domain_violated_plane() {
            use crate::ssi::certify::{Lane, Limbs, Refused, certify_branch};
            use crate::ssi::{ChartedNurbs, SsiOperand};
            let point = Interval::from_bounds(-1.0, 0.0).sqrt() + iv(2.0);
            let plane = geom::Surface::Plane {
                frame: geom::Frame::new(
                    on_line(),
                    Vec3::new(iv(0.0), point, iv(0.0)),
                    Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
                ),
            };
            let patch = unit_patch();
            let wall = ChartedNurbs::mint(&patch).expect("the unit patch mints");
            let carrier = geom::NurbsCurve3::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![
                    Point3::new(iv(0.1), iv(0.5), iv(0.0)),
                    Point3::new(iv(0.9), iv(0.5), iv(0.0)),
                ],
                vec![geom_core::Real::one(); 2],
            )
            .expect("valid carrier");
            let pcurve = u_line();
            let got = certify_branch(
                &geom::Curve3::Nurbs(std::sync::Arc::new(carrier)),
                (iv(0.0), iv(1.0)),
                Lane::AtRest {
                    a: &SsiOperand::Analytic(&plane),
                    b: &SsiOperand::Nurbs(wall),
                    pcurve_a: None,
                    pcurve_b: Some(&pcurve),
                },
                iv(1.0),
                geom_core::Band::new(1e-9, 1e-8).expect("a valid band"),
                Limbs::Tube,
                &mut Refused::default(),
            );
            assert!(
                matches!(
                    got,
                    Err(SsiError::UnsupportedCertificate { what })
                        if what == crate::ssi::certify::CHART_TUBE_PARTNER_INEXACT
                ),
                "a domain-violated plane normal reached limb 3's rungs: {:?}",
                got.err()
            );
        }

        /// The same principle on the PCURVE: a control coordinate that left
        /// its domain carries real endpoints (`sqrt([−1, 0.01]) + 0.1` is
        /// about `[0.1, 0.2]` at `Trv`), the span window's hull refuses it as NaI,
        /// and NaI's NaN endpoints must not become a chart window — a NaN
        /// end mints no `ParamRange`, where a window landed on the first
        /// span would certify the derivative boxes of an arbitrary cell.
        #[test]
        fn a_violated_pcurve_coordinate_cannot_certify() {
            let bad = Interval::from_bounds(-1.0, 0.01).sqrt() + iv(0.1);
            let (lo, hi) = (
                geom_core::test_support::RawEnds::lo(bad),
                geom_core::test_support::RawEnds::hi(bad),
            );
            assert!(
                (0.09..0.21).contains(&lo) && (0.09..0.21).contains(&hi),
                "fixture drifted: [{lo}, {hi}] is not a real bracket near [0.1, 0.2]"
            );
            assert!(!bad.is_certified(), "fixture drifted: it certifies");
            let pcurve = NurbsCurve2::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![Point2::new(bad, iv(0.5)), Point2::new(iv(0.9), iv(0.5))],
                vec![geom_core::Real::one(); 2],
            )
            .expect("valid pcurve");
            let normal = Vec3::new(iv(0.0), iv(2.0), iv(0.0));
            let verdict = probe_tube_chart(
                &pcurve,
                &NurbsBoxes::new(&unit_patch()),
                &plane_at(on_line(), normal),
                (
                    0.0,
                    (0.01, 0.01),
                    [None, None],
                    crate::ssi::ChartLayout::Runs,
                ),
                at_ends(),
                ChainRead::Whole,
            );
            assert!(
                matches!(verdict, Ok(None)),
                "a pcurve whose control coordinate left its domain produced the \
                 transversality verdict {verdict:?} — the span window's refused \
                 hull was read for its endpoints"
            );
        }

        /// **A chart constant across the locus refuses by name, at the
        /// first rung.** On a patch whose net is one point, `S_u` and
        /// `S_v` are exactly zero, so the stretch along e⊥ is zero over
        /// every window; a smaller pad's window lies inside this one, so
        /// answering "no enclosure, try the next rung" would only run the
        /// ladder down to `TubeProbeSilent`, the wrong diagnosis.
        #[test]
        fn a_chart_constant_across_the_locus_refuses_rather_than_trying_a_smaller_rung() {
            let p = Point3::new(iv(0.3), iv(0.3), iv(0.0));
            let point_patch = NurbsSurface::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![p; 4],
                vec![geom_core::Real::one(); 4],
            )
            .expect("a patch a caller can build");
            let normal = Vec3::new(iv(0.0), iv(2.0), iv(0.0));
            let verdict = probe_tube_chart(
                &u_line(),
                &NurbsBoxes::new(&point_patch),
                &plane_at(on_line(), normal),
                (
                    0.0,
                    (0.01, 0.01),
                    [None, None],
                    crate::ssi::ChartLayout::Runs,
                ),
                at_ends(),
                ChainRead::Whole,
            );
            assert!(
                matches!(
                    verdict,
                    Err(SsiError::TubeDegenerate(
                        TubeDegeneracy::WallConstantAcrossLocus
                    ))
                ),
                "a chart constant across the locus answered {verdict:?} instead of \
                 refusing by name"
            );
        }

        /// **A chart constant across the locus refuses by name when its
        /// net is not one point.** Rows `a, a` and `b, b`: `S_v` is exactly
        /// zero and `S_u` is not. The tube windows are cut below the span,
        /// and `a − c`, `b − c` do not round exactly, so the cut box alone
        /// reads `S_v` as a few ulps around zero rather than zero; met with
        /// the whole cell's exact zero, the stretch along e⊥ = `e_v` is
        /// zero again and the probe names the degeneracy rather than
        /// reporting a margin of 0.
        #[test]
        fn a_chart_constant_across_the_locus_refuses_on_a_net_that_is_not_one_point() {
            let a = Point3::new(iv(0.1), iv(0.1), iv(0.1));
            let b = Point3::new(iv(0.7), iv(0.7), iv(0.7));
            let ridge = NurbsSurface::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![a, a, b, b],
                vec![geom_core::Real::one(); 4],
            )
            .expect("a patch a caller can build");
            let normal = Vec3::new(iv(0.0), iv(2.0), iv(0.0));
            let verdict = probe_tube_chart(
                &u_line(),
                &NurbsBoxes::new(&ridge),
                &plane_at(on_line(), normal),
                (
                    0.0,
                    (0.01, 0.01),
                    [None, None],
                    crate::ssi::ChartLayout::Runs,
                ),
                at_ends(),
                ChainRead::Whole,
            );
            assert!(
                matches!(
                    verdict,
                    Err(SsiError::TubeDegenerate(
                        TubeDegeneracy::WallConstantAcrossLocus
                    ))
                ),
                "a chart constant along v answered {verdict:?} instead of refusing by name"
            );
        }

        /// **A pcurve with no tangent refuses by name, at the first
        /// rung.** A linear pcurve whose two control points coincide has
        /// a zero tangent everywhere; the tangent is the pcurve's whatever
        /// the pad, so trying the next rung reads the same zero.
        #[test]
        fn a_pcurve_with_no_tangent_refuses_rather_than_trying_a_smaller_rung() {
            let still = NurbsCurve2::new(
                geom_core::spline::Knots::from(linear_kv()).fixture_at(geom_core::Real::from_f64),
                vec![Point2::new(iv(0.5), iv(0.5)), Point2::new(iv(0.5), iv(0.5))],
                vec![geom_core::Real::one(); 2],
            )
            .expect("a pcurve a caller can build");
            let normal = Vec3::new(iv(0.0), iv(2.0), iv(0.0));
            let verdict = probe_tube_chart(
                &still,
                &NurbsBoxes::new(&unit_patch()),
                &plane_at(on_line(), normal),
                (
                    0.0,
                    (0.01, 0.01),
                    [None, None],
                    crate::ssi::ChartLayout::Runs,
                ),
                at_ends(),
                ChainRead::Whole,
            );
            assert!(
                matches!(
                    verdict,
                    Err(SsiError::TubeDegenerate(
                        TubeDegeneracy::PcurveTangentUnusable
                    ))
                ),
                "a pcurve with no tangent answered {verdict:?} instead of refusing by name"
            );
        }

        /// **A ladder that refuses on runs at every rung is laid again
        /// per span, and certifies there, recording the layout**, on
        /// [`super::super::spans_only`]'s pose: runs refuse at every
        /// rung, and spans certify at the floor. The accounting pass
        /// then banks the per-span chain the certificate records.
        ///
        /// Red against: no ladder fallback (the runs' refusal stands); a
        /// fallback that records runs; a reader that lays runs whatever
        /// the certificate records (the accounting pass banks the runs).
        #[test]
        fn a_ladder_refusing_on_runs_certifies_per_span_and_records_it() {
            use super::super::{ChartLayout, chart_ladder, limb_three, tests::LADDER_FALLBACKS};

            let pose = super::super::spans_only();
            let form =
                crate::ssi::certify::chart_partner_form(&pose.rod).expect("a cylinder has a form");
            let boxes = NurbsBoxes::new(&pose.wall);
            let phi = crate::ssi::enclose::ChartPhi(&form);
            let ends = pose.ends();
            let probe = |radius: f64, layout| {
                probe_tube_chart(
                    &pose.pcurve,
                    &boxes,
                    phi,
                    (radius, (radius, radius), [None, None], layout),
                    (ends, pose.band),
                    ChainRead::Whole,
                )
            };
            let on_runs = limb_three((pose.extent, 1.0f64), pose.band, |radius| {
                probe(radius, ChartLayout::Runs)
            });
            assert!(on_runs.is_err(), "runs refuse at every rung: {on_runs:?}");
            LADDER_FALLBACKS.with(|k| k.set(0));
            let windows =
                |r, layout| super::super::chart_tube(&pose.pcurve, (r, r), [None, None], layout);
            let (rung, _) = chart_ladder(
                (pose.extent, 1.0f64),
                pose.band,
                windows,
                |_| false,
                |r, layout, _| probe(r, layout),
            )
            .expect("the ladder laid per span certifies");
            assert_eq!(
                LADDER_FALLBACKS.with(core::cell::Cell::get),
                1,
                "the fallback ran once"
            );
            let crate::ssi::SsiTube::Chart {
                pad_u,
                pad_v,
                nodes,
                layout: ChartLayout::Spans,
                ..
            } = rung.tube
            else {
                panic!(
                    "the certificate records the layout that proved it: {:?}",
                    rung.tube
                )
            };
            // A reader of the certificate lays the windows it records:
            // the accounting pass banks the per-span chain, not the runs.
            let laid = |layout| {
                super::super::chart_tube(&pose.pcurve, (pad_u, pad_v), nodes, layout)
                    .expect("the chain lays")
                    .into_iter()
                    .map(|w| w.rect)
                    .collect::<Vec<_>>()
            };
            assert_ne!(
                laid(ChartLayout::Runs),
                laid(ChartLayout::Spans),
                "runs and spans lay different chains at the certified pads"
            );
            let branch = pose.branch(super::super::SsiCertificate {
                on_locus: None,
                hull_sup: 0.0,
                tube: rung.tube,
                tube_transversality: 1.0,
                tube_boxes: rung.boxes,
            });
            assert_eq!(
                crate::ssi::branch_chart_tubes(&branch),
                laid(ChartLayout::Spans),
                "the accounting pass banks the chain the certificate records"
            );
        }

        /// **The certificate of a pose limb 3 proves only per span is
        /// laid per span**: [`super::super::spans_only`]'s carrier through
        /// [`super::super::certify_located`], limb 3 alone, as the chart
        /// lane certifies a trace. It certifies, and its tube records
        /// [`ChartLayout::Spans`](super::super::ChartLayout::Spans).
        ///
        /// Red against: the chart lane's ladder over runs alone, without
        /// [`super::super::chart_ladder`]'s fallback (the pose refuses).
        #[test]
        fn a_pose_proved_only_per_span_is_certified_per_span() {
            let pose = super::super::spans_only();
            let cert = pose.certified().expect("the chart lane certifies the pose");
            assert!(
                matches!(
                    cert.tube,
                    crate::ssi::SsiTube::Chart {
                        layout: super::super::ChartLayout::Spans,
                        ..
                    }
                ),
                "the certificate records the per-span chain: {:?}",
                cert.tube
            );
        }

        /// **A run whose middle lands on a stalled knot reads its
        /// tangent at a span midpoint, and is probed.** A degree-2
        /// pcurve along `v = 0.5` with a C0 knot at `t = 1` whose right
        /// span starts stalled (`P3 = P2`): the derivative read at
        /// `t = 1` is zero, while both span midpoints read `(0.1, 0)`.
        /// At a pad of `0.25` the two spans are one run, whose middle is
        /// that knot; the tangent there names no direction, but the pad
        /// chose the point, not the pcurve, and a narrower rung (a window
        /// per span) reads both midpoints. So the probe reads the run's
        /// nearest span midpoint and measures, at both pads, rather than
        /// refusing by name.
        #[test]
        fn a_run_middle_on_a_stalled_knot_is_read_at_a_span_midpoint() {
            use super::super::chart_tube;

            let pc = NurbsCurve2::new(
                geom_core::spline::Knots::from(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2)
                        .expect("valid knots"),
                )
                .fixture_at(geom_core::Real::from_f64),
                [(0.1, 0.5), (0.15, 0.5), (0.2, 0.5), (0.2, 0.5), (0.3, 0.5)]
                    .iter()
                    .map(|&(u, v)| Point2::new(iv(u), iv(v)))
                    .collect(),
                vec![geom_core::Real::one(); 5],
            )
            .expect("a pcurve a caller can build");
            let runs = chart_tube(
                &pc,
                (0.25, 0.25),
                [None, None],
                crate::ssi::ChartLayout::Runs,
            )
            .expect("certified hulls");
            assert!(
                runs.len() == 1 && runs[0].mid == 1.0,
                "the two spans are one run, its middle on the knot: {runs:?}"
            );
            let t = pc.deriv_at(1.0);
            assert!(
                geom_core::test_support::RawEnds::hi(t.x)
                    .abs()
                    .max(geom_core::test_support::RawEnds::hi(t.y).abs())
                    <= 0.0,
                "the knot reads a zero tangent"
            );
            let at = |u: f64| Box3 {
                x: Interval::from_bounds(u, u),
                y: Interval::from_bounds(0.5, 0.5),
                z: Interval::from_bounds(0.0, 0.0),
            };
            let band = geom_core::Band::new(1e-9, 1e-8).expect("a valid band");
            let normal = Vec3::new(iv(0.0), iv(2.0), iv(0.0));
            for pad in [0.25, 0.05] {
                let verdict = probe_tube_chart(
                    &pc,
                    &NurbsBoxes::new(&unit_patch()),
                    &plane_at(on_line(), normal),
                    (0.0, (pad, pad), [None, None], crate::ssi::ChartLayout::Runs),
                    ([at(0.1), at(0.3)], band),
                    ChainRead::Whole,
                );
                assert!(
                    matches!(&verdict, Ok(Some(r)) if r.clearance.is_some_and(|c| c.clear().is_some())),
                    "at a pad of {pad} the probe answered {verdict:?} instead of measuring"
                );
            }
        }
    }

    /// A degree-2 carrier on `[0, 1]` with the given interior knots.
    #[allow(clippy::unwrap_used)]
    fn carrier(interior: &[f64]) -> geom::NurbsCurve3<f64> {
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        let mut knots = vec![0.0, 0.0, 0.0];
        knots.extend_from_slice(interior);
        knots.extend([1.0, 1.0, 1.0]);
        let kv = KnotVector::clamped(knots, 2).unwrap();
        let n = kv.control_count();
        #[allow(clippy::cast_precision_loss)]
        let control = (0..n).map(|i| Point3::new(i as f64, 0.0, 0.0)).collect();
        geom::NurbsCurve3::new(
            geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
            control,
            vec![geom_core::Real::one(); n],
        )
        .unwrap()
    }

    /// `cert_grid` is the DOMAIN's 32nds, a grid point skipped up to
    /// and including `GRID_CLEARANCE` of the spacing (`2⁻¹³`) from a
    /// knot: `0.5` is a knot, and `2/32` is skipped beside a knot
    /// exactly `2⁻¹³` above it, while a knot one ulp further than that
    /// above `12/32` leaves `12/32` standing.
    #[test]
    fn cert_grid_skips_a_grid_point_up_to_the_clearance_from_a_knot() {
        let c = geom_core::spline::algebra::grid_clearance(0.0, 1.0, super::SSI_CERT_SPANS);
        let near = 0.0625 + c;
        let clear = (0.375 + c).next_up();
        let grid = super::cert_grid(carrier(&[near, clear, 0.5]).knots_f64_interim());
        let want: Vec<f64> = (1..32)
            .filter(|&k| k != 2 && k != 16)
            .map(|k| f64::from(k) / 32.0)
            .collect();
        assert_eq!(grid, want);
    }

    /// The box chain has no cliff at any distance of a stated
    /// knot from a grid point: a degree-1 carrier bent at every offset
    /// of [`crate::grid_offsets::knot_offsets`] from the second point of
    /// the [`super::SSI_CERT_SPANS`] grid gives every
    /// box the direction of the leg it lies on as its axis, to `1e-10`,
    /// and at least one box per grid span.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn the_refine_grid_box_axes_have_no_cliff_at_any_knot_offset() {
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        use geom_core::test_support::RawEnds as _;
        let bend = [0.9, 0.1, 0.3];
        let unit = |d: [f64; 3]| {
            let n = d.iter().map(|x| x * x).sum::<f64>().sqrt();
            d.map(|x| x / n)
        };
        let legs = [unit(bend), unit([0.1, 0.9, 0.7])];
        let (_, offsets) = crate::grid_offsets::knot_offsets(super::SSI_CERT_SPANS, 2);
        let rows: Vec<(String, f64, usize)> = offsets
            .into_iter()
            .map(|(label, k)| {
                let kv = KnotVector::clamped(vec![0.0, 0.0, k, 1.0, 1.0], 1).unwrap();
                let control = vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(bend[0], bend[1], bend[2]),
                    Point3::new(1.0, 1.0, 1.0),
                ];
                let curve = geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                    control,
                    vec![geom_core::Real::one(); 3],
                )
                .unwrap();
                let chain: Vec<super::ChainBox<f64>> = super::CoverBase::of(&curve)
                    .links
                    .iter()
                    .map(|l| (l.raw, l.e, l.span))
                    .collect();
                let worst = chain
                    .iter()
                    .map(|(b, axis, _)| {
                        let leg = legs[usize::from(b.x.hi() > bend[0])];
                        (axis.x - leg[0])
                            .abs()
                            .max((axis.y - leg[1]).abs())
                            .max((axis.z - leg[2]).abs())
                    })
                    // A NaN axis (a zero tangent) must surface, not fold away.
                    .fold(0.0, |a: f64, e| if e.is_nan() || e > a { e } else { a });
                (label, worst, chain.len())
            })
            .collect();
        let table: String = rows
            .iter()
            .map(|(label, worst, n)| {
                format!("\n  {label:>26}: axis error {worst:.4e} over {n} boxes")
            })
            .collect();
        for (label, worst, n) in &rows {
            assert!(
                *n >= super::SSI_CERT_SPANS,
                "knot {label}: {n} boxes{table}"
            );
            assert!(*worst < 1e-10, "knot {label}: an axis left its leg{table}");
        }
    }

    /// `chart_breaks` skips a grid point up to the clearance (`2⁻¹³`,
    /// `GRID_CLEARANCE` of the spacing) from a knot of either curve: a
    /// carrier knot that far above `2/32` drops `2/32`, a pcurve knot
    /// that far below `12/32` drops `12/32`, and a pcurve knot one ulp
    /// further below `20/32` leaves it standing with every other 32nd.
    #[test]
    fn chart_breaks_skip_a_grid_point_up_to_the_clearance_from_either_curves_knot() {
        let c = geom_core::spline::algebra::grid_clearance(0.0, 1.0, super::SSI_CERT_SPANS);
        let above = 0.0625 + c;
        let below = 0.375 - c;
        let past = (0.625 - c).next_down();
        let breaks = super::chart_breaks(
            carrier(&[above]).knots_f64_interim(),
            carrier(&[below, past]).knots_f64_interim(),
        );
        let want: Vec<f64> = (1..32)
            .filter(|&k| k != 2 && k != 12)
            .map(|k| f64::from(k) / 32.0)
            .collect();
        assert_eq!(breaks, want);
    }

    /// **`refined_net` encloses the exact refined net** of the described
    /// carrier. A rational cubic on non-dyadic knots, controls and
    /// weights, refined at [`super::cert_grid`]: every point contains the
    /// exact quotient of the refined homogeneous channels, by Boehm's
    /// insertion in exact rationals (`crate::exact_q`). The contrast arm
    /// refines the same carrier at `f64` (`refine_knots`) and lifts it
    /// thin, which misses the exact net where an insertion rounds: the
    /// shape this row is red for. Two coordinate channels, or a zero
    /// weight, refuse the net; a channel of the wrong length refuses its
    /// own entries.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used)]
    fn refined_net_encloses_the_exact_refined_net() {
        use geom::NurbsCurve3;
        use geom_core::spline::KnotVector;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Point3};

        use crate::exact_q::{Q, refine_u};

        let knots = vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0];
        let kv = KnotVector::clamped(knots.clone(), 3).unwrap();
        let ctl = [
            [0.1, 0.2, 0.3],
            [0.9, 1.3, -0.3],
            [1.7, -0.6, 0.4],
            [2.3, 0.7, 1.3],
            [3.1, 0.1, 0.7],
            [3.7, 0.9, -0.1],
        ];
        let weights = vec![1.0, 0.3, 2.7, 0.6, 1.1, 0.9];
        let thin = |x: f64| Interval::from_bounds(x, x);
        let coords: Vec<Vec<Interval>> = (0..3)
            .map(|d| ctl.iter().map(|p| thin(p[d])).collect())
            .collect();
        let held: Vec<Interval> = weights.iter().map(|&w| thin(w)).collect();
        let (fine, net, _, _) = super::refined_net(&kv, &held, &coords).unwrap();
        let breaks = super::cert_grid(&kv);
        let exact: Vec<[Q; 4]> = ctl
            .iter()
            .zip(&weights)
            .map(|(p, &w)| {
                let w = Q::of(w);
                let [x, y, z] = p.map(|c| w.mul(&Q::of(c)));
                [x, y, z, w]
            })
            .collect();
        let (exact, exact_knots) = refine_u(&exact, (ctl.len(), 1), (&knots, 3), &breaks);
        assert_eq!(exact_knots, fine.knots());
        let misses = |pts: &dyn Fn(usize, usize) -> Interval| -> Vec<String> {
            let mut out = Vec::new();
            for (k, h) in exact.iter().enumerate() {
                for c in 0..3 {
                    let p = pts(k, c);
                    if !h[c].div(&h[3]).within(p.lo(), p.hi()) {
                        out.push(format!("{k}.{c}"));
                    }
                }
            }
            out
        };
        let missed = misses(&|k, c| net[c][k]);
        assert!(
            missed.is_empty(),
            "refined_net missed the exact net at {missed:?}"
        );
        let curve = NurbsCurve3::new(
            geom_core::spline::Knots::from(kv.clone()).fixture_at(geom_core::Real::from_f64),
            ctl.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect(),
            weights.clone(),
        )
        .unwrap();
        let lifted = curve.refine_knots(&breaks).unwrap();
        let at = |k: usize, c: usize| {
            let p = lifted.control()[k];
            thin([p.x, p.y, p.z][c])
        };
        assert!(
            !misses(&at).is_empty(),
            "the f64-refined net must miss the exact one somewhere, or this row cannot tell \
             the two apart"
        );
        assert!(super::refined_net(&kv, &held, &coords[..2]).is_none());
        // A refined weight not certainly positive refuses the net.
        let mut zero = held.clone();
        zero[0] = thin(0.0);
        assert!(super::refined_net(&kv, &zero, &coords).is_none());
        // A channel of the wrong length comes back refused, entry by entry.
        let mut short = coords.clone();
        short[1].pop();
        let (_, net, _, _) = super::refined_net(&kv, &held, &short).unwrap();
        assert!(net[1].iter().all(|x| !x.is_certified()));
        assert!(net[0].iter().all(|x| x.is_certified()));
    }

    /// **A link's box is its own span's, and not its neighbours'.** A
    /// quarter of the unit circle on eight even quintic spans, cut to the
    /// certificate's grid: a box reaches past the arc its link holds by its
    /// polygon's sag alone. Red against the hull of the window's six control
    /// points, two of which stand a span away on either side: it is over twice
    /// as long.
    #[test]
    fn a_link_is_as_long_as_its_own_span() {
        let curve = quarter_circle();
        let cover = super::CoverBase::of(&curve);
        assert!(cover.links.len() >= 8, "{}", cover.links.len());
        for link in &cover.links {
            let arc = (link.span.1 - link.span.0) * core::f64::consts::FRAC_PI_2;
            let width = link.raw.width();
            assert!(width < 1.1 * arc, "{:?}: {width} on {arc}", link.span);
        }
    }

    /// **A chart window's span is hulled in its own points too**: the
    /// quarter circle as a pcurve, a rational one beside it. Each hull holds
    /// its span's arc and is no wider than a tenth past it. Red against the
    /// hull of the span's window of control points.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_pcurve_spans_hull_is_as_long_as_its_own_span() {
        use geom::NurbsCurve2;
        let of = quarter_circle();
        let flat: Vec<_> = (of.control().iter())
            .map(|p| geom_core::Point2::new(p.x, p.y))
            .collect();
        let uneven: Vec<f64> = (0..flat.len()).map(|i| [1.0, 1.1, 0.9][i % 3]).collect();
        for weights in [vec![1.0; flat.len()], uneven] {
            let pcurve = NurbsCurve2::new(of.knot_values().clone(), flat.clone(), weights).unwrap();
            let (_, hulls) = super::span_hulls(&pcurve).unwrap();
            assert_eq!(hulls.len(), 8);
            for span in &hulls {
                let (a, b) = span.ends;
                let arc: Vec<_> = (0..=32)
                    .map(|k| pcurve.eval(a + (b - a) * f64::from(k) / 32.0))
                    .collect();
                for (what, held, at) in [
                    (
                        "u",
                        span.hull.u,
                        arc.iter().map(|p| p.x).collect::<Vec<_>>(),
                    ),
                    ("v", span.hull.v, arc.iter().map(|p| p.y).collect()),
                ] {
                    let lo = at.iter().copied().fold(f64::INFINITY, f64::min);
                    let hi = at.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                    assert!(
                        held.0 <= lo + 1e-15 && hi <= held.1 + 1e-15,
                        "{:?} {what}: {held:?} holds {lo}..{hi}",
                        span.ends
                    );
                    // A flat stretch's hull is its sag's, a hundredth.
                    assert!(
                        held.1 - held.0 <= 1.1 * (hi - lo) + 0.01,
                        "{:?} {what}: {held:?} over {lo}..{hi}",
                        span.ends
                    );
                }
            }
        }
    }

    /// **The narrow rung's links are short however long the spans are**,
    /// each a part of its own span, the parts end to end; and a node end's
    /// link is its cube's, so it stays whole. On [`quarter_circle`], whose
    /// box is a metre across and whose spans are a fifth of that. Red where
    /// the links are not cut, and where a node's is.
    #[test]
    fn the_narrow_rungs_links_are_short_and_a_nodes_stays_whole() {
        let curve = quarter_circle();
        let spans: Vec<(f64, f64)> = (super::CoverBase::of(&curve).links.iter())
            .map(|l| l.span)
            .collect();
        let short = |nodes| super::CoverBase::of(&curve).shortened(nodes).links;
        for (nodes, whole) in [([None, None], 0), ([Some(0.1), None], 1)] {
            let links = short(nodes);
            assert_eq!(
                links[0].span == spans[0],
                whole == 1,
                "the first link's span: {:?}",
                links[0].span
            );
            assert!(links.windows(2).all(|w| w[0].span.1 == w[1].span.0));
            for link in &links[whole..] {
                // Even parts of a span are not quite as long as each other.
                let width = link.raw.width();
                assert!(width < 1.1 * super::NARROW_LINK, "{:?}: {width}", link.span);
            }
        }
        let links = short([None, Some(0.1)]);
        assert_eq!(links.last().map(|l| l.span), spans.last().copied());
    }

    /// A quarter of the unit circle on eight even quintic spans.
    #[allow(clippy::unwrap_used)]
    fn quarter_circle() -> geom::NurbsCurve3<f64> {
        use geom::NurbsCurve3;
        use geom_core::spline::KnotVector;

        let ends = |t: f64| core::iter::repeat_n(t, 5);
        let knots: Vec<f64> = ends(0.0)
            .chain((0..=8).map(|i| f64::from(i) / 8.0))
            .chain(ends(1.0))
            .collect();
        let kv = KnotVector::clamped(knots, 5).unwrap();
        let sites: Vec<f64> = kv.greville_abscissae().collect();
        let points: Vec<_> = (sites.iter())
            .map(|t| {
                let (s, c) = libm::sincos(t * core::f64::consts::FRAC_PI_2);
                geom_core::Point3::new(c, s, 0.0)
            })
            .collect();
        let on = geom::Collocation::on(&sites, kv).unwrap();
        NurbsCurve3::<f64>::interpolate_on(&points, &on).unwrap()
    }

    /// **The tube's box chain encloses the described carrier, at `f64`
    /// and at `Interval`.** The rational cubic of
    /// `refined_net_encloses_the_exact_refined_net`: each box of
    /// [`super::CoverBase::of`] contains the exact Bézier points of its span
    /// (Boehm's insertion in exact rationals, every knot to full
    /// multiplicity), so by the convex hull property it contains the
    /// carrier's own arc over the span.
    /// A chain read off the `f64` insertion plan (`refine_knots`) misses
    /// some extremal point by its rounding.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn the_box_chain_encloses_each_spans_exact_bezier_points_at_every_scalar() {
        use geom::NurbsCurve3;
        use geom_core::spline::KnotVector;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Point3};

        use crate::exact_q::{Q, refine_u};
        use crate::ssi::enclose::Box3;

        let knots = vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0];
        let kv = KnotVector::clamped(knots.clone(), 3).unwrap();
        let ctl = [
            [0.1, 0.2, 0.3],
            [0.9, 1.3, -0.3],
            [1.7, -0.6, 0.4],
            [2.3, 0.7, 1.3],
            [3.1, 0.1, 0.7],
            [3.7, 0.9, -0.1],
        ];
        let weights = vec![1.0, 0.3, 2.7, 0.6, 1.1, 0.9];
        let curve = NurbsCurve3::new(
            geom_core::spline::Knots::from(kv.clone()).fixture_at(geom_core::Real::from_f64),
            ctl.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect(),
            weights.clone(),
        )
        .unwrap();
        let exact: Vec<[Q; 4]> = ctl
            .iter()
            .zip(&weights)
            .map(|(p, &w)| {
                let w = Q::of(w);
                let [x, y, z] = p.map(|c| w.mul(&Q::of(c)));
                [x, y, z, w]
            })
            .collect();
        // Each of the grid's knots three times, and the carrier's own twice more.
        let mut breaks: Vec<f64> = super::cert_grid(&kv)
            .iter()
            .flat_map(|&t| [t; 3])
            .chain([0.3, 0.3, 0.7, 0.7])
            .collect();
        breaks.sort_by(f64::total_cmp);
        let (exact, fine) = refine_u(&exact, (ctl.len(), 1), (&knots, 3), &breaks);
        let spans: Vec<usize> = (3..fine.len() - 4)
            .filter(|&i| fine[i] < fine[i + 1])
            .collect();
        let misses = |chain: &[Box3]| -> Vec<String> {
            assert_eq!(chain.len(), spans.len(), "one box per non-empty span");
            let mut out = Vec::new();
            for (bx, &i) in chain.iter().zip(&spans) {
                for (k, h) in exact.iter().enumerate().take(i + 1).skip(i - 3) {
                    for (c, iv) in [bx.x, bx.y, bx.z].into_iter().enumerate() {
                        if !h[c].div(&h[3]).within(iv.lo(), iv.hi()) {
                            out.push(format!("span {i} point {k}.{c}"));
                        }
                    }
                }
            }
            out
        };
        let at_f64: Vec<Box3> = super::CoverBase::of(&curve)
            .links
            .iter()
            .map(|l| l.raw)
            .collect();
        let at_f64 = misses(&at_f64);
        assert!(at_f64.is_empty(), "f64 chain missed {at_f64:?}");
        let at_interval: Vec<Box3> = super::CoverBase::of(&curve.included::<geom_core::Interval>())
            .links
            .iter()
            .map(|l| l.raw)
            .collect();
        let at_interval = misses(&at_interval);
        assert!(
            at_interval.is_empty(),
            "Interval chain missed {at_interval:?}"
        );
        // Contrast: hulls of the f64-planned refinement, lifted thin.
        let planned = curve.refine_knots(&breaks).unwrap();
        let hull = |xs: &[Point3<f64>], c: usize| {
            let v = xs.iter().map(|p| [p.x, p.y, p.z][c]);
            let lo = v.clone().fold(f64::INFINITY, f64::min);
            let hi = v.fold(f64::NEG_INFINITY, f64::max);
            Interval::from_bounds(lo, hi)
        };
        let planned: Vec<Box3> = spans
            .iter()
            .map(|&i| {
                let net = &planned.control()[i - 3..=i];
                Box3 {
                    x: hull(net, 0),
                    y: hull(net, 1),
                    z: hull(net, 2),
                }
            })
            .collect();
        assert!(
            !misses(&planned).is_empty(),
            "the f64-planned chain must miss the exact net somewhere, or this row cannot tell \
             the two apart"
        );
    }

    /// **A link's halves are the same curve over half the span.** The
    /// rational cubic of `refined_net_encloses_the_exact_refined_net`,
    /// every link of its first cover halved, and each half again: a
    /// part's box holds the carrier at seventeen parameters of its span
    /// (to the evaluator's rounding), the two parts tile their parent's
    /// span, and each lies within its parent's box and is narrower. Red
    /// where a part is restricted to another span, or hulled from the
    /// Cartesian net of a carrier whose weights differ.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_links_halves_enclose_the_carrier_over_their_spans() {
        use geom::NurbsCurve3;
        use geom_core::Point3;
        use geom_core::spline::KnotVector;
        use geom_core::test_support::RawEnds as _;
        // What a cut may round at coordinates of this size, and more.
        const CUT: f64 = 1e-13;
        let kv =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let ctl = [
            [0.1, 0.2, 0.3],
            [0.9, 1.3, -0.3],
            [1.7, -0.6, 0.4],
            [2.3, 0.7, 1.3],
            [3.1, 0.1, 0.7],
            [3.7, 0.9, -0.1],
        ];
        let curve = NurbsCurve3::new(
            kv,
            ctl.iter().map(|p| Point3::new(p[0], p[1], p[2])).collect(),
            vec![1.0, 0.3, 2.7, 0.6, 1.1, 0.9],
        )
        .unwrap();
        let base = super::CoverBase::of(&curve);
        assert!(base.links.len() >= 32, "the first cover");
        let mut parts = 0;
        let mut level: Vec<super::Link<f64>> = base.links.clone();
        for depth in 0..2 {
            let mut next = Vec::new();
            for parent in &level {
                let [a, b] = base.halves(parent).unwrap();
                assert!(
                    a.span.0 == parent.span.0 && a.span.1 == b.span.0 && b.span.1 == parent.span.1,
                    "depth {depth}: the halves tile {:?}",
                    parent.span
                );
                for half in [a, b] {
                    let sides = |bx: crate::ssi::enclose::Box3| [bx.x, bx.y, bx.z];
                    for (side, of) in sides(half.raw).into_iter().zip(sides(parent.raw)) {
                        assert!(
                            of.lo() - CUT <= side.lo() && side.hi() <= of.hi() + CUT,
                            "depth {depth}: a half within its parent's box"
                        );
                    }
                    assert!(
                        half.raw.width() < parent.raw.width(),
                        "depth {depth}: a half is narrower"
                    );
                    let own = curve
                        .deriv(geom::mid_param(half.span.0, half.span.1))
                        .normalize();
                    assert!(
                        half.e.equals_exactly(own) && (half.e - parent.e).norm() > 1e-6,
                        "depth {depth}, span {:?}: a half's axis is the carrier's tangent at \
                         its own middle, not its parent's",
                        half.span
                    );
                    for k in 0..=16 {
                        let t = half.span.0 + (half.span.1 - half.span.0) * f64::from(k) / 16.0;
                        let p = curve.eval(t);
                        for (side, c) in sides(half.raw).into_iter().zip([p.x, p.y, p.z]) {
                            assert!(
                                side.lo() - 1e-14 <= c && c <= side.hi() + 1e-14,
                                "depth {depth}, span {:?}: the carrier at {t} lies in its part",
                                half.span
                            );
                        }
                    }
                    parts += 1;
                    next.push(half);
                }
            }
            level = next;
        }
        assert!(parts >= 6 * 32, "{parts} parts read");
    }

    /// `cert_grid`'s cut-off: a carrier with `SSI_CERT_SPANS + degree`
    /// control points takes no breaks, one with a control point fewer
    /// still takes the whole grid. The interior knots are odd 128ths,
    /// none on the 32nds grid.
    #[test]
    fn cert_grid_leaves_a_carrier_at_the_cut_off_alone() {
        let odd = |n: i32| -> Vec<f64> { (0..n).map(|j| f64::from(2 * j + 1) / 128.0).collect() };
        let at = carrier(&odd(31));
        assert_eq!(
            at.knots_f64_interim().control_count(),
            super::SSI_CERT_SPANS + 2
        );
        assert!(super::cert_grid(at.knots_f64_interim()).is_empty());
        let below = carrier(&odd(30));
        assert_eq!(below.knots_f64_interim().control_count(), 33);
        assert_eq!(super::cert_grid(below.knots_f64_interim()).len(), 31);
    }

    /// **Each pad widens its own axis.** A one-span linear pcurve whose
    /// hull is `[0.2, 0.6] × [0.4, 0.5]`, padded by different amounts
    /// along `u` and `v`: the window is the hull widened by `pad_u` along
    /// `u` and by `pad_v` along `v`, bit for bit, and its midpoint is the
    /// span's.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used)]
    fn each_pad_widens_its_own_axis_of_the_window() {
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;

        use super::chart_tube;

        let pc = NurbsCurve2::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point2::new(0.2, 0.4), Point2::new(0.6, 0.5)],
            vec![geom_core::Real::one(); 2],
        )
        .unwrap();
        let (pad_u, pad_v) = (0.125, 0.375);
        let windows = chart_tube(
            &pc,
            (pad_u, pad_v),
            [None, None],
            crate::ssi::ChartLayout::Runs,
        )
        .expect("certified hulls");
        assert_eq!(windows.len(), 1, "one span, one window");
        let w = windows[0];
        let got = [w.rect.u.0, w.rect.u.1, w.rect.v.0, w.rect.v.1, w.mid].map(f64::to_bits);
        let want = [0.2 - pad_u, 0.6 + pad_u, 0.4 - pad_v, 0.5 + pad_v, 0.5].map(f64::to_bits);
        assert_eq!(
            got, want,
            "window {:?} mid {}: u must widen by pad_u and v by pad_v",
            w.rect, w.mid
        );
    }

    /// **A window hulls a run of spans while the run stays within its
    /// pad.** A linear pcurve of eight spans, each `0.1` along `u` at a
    /// constant `v`: at a pad of `0.25` a run of two spans (`0.2`) fits
    /// and one of three (`0.3`) does not, so four windows, each two
    /// spans' hull widened by the pad, their parameter ends abutting; at
    /// a pad of `0.05` every span is wider than its pad and is a window
    /// alone, eight of them.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::cast_precision_loss)]
    fn a_window_hulls_a_run_of_spans_within_its_pad() {
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;

        use super::chart_tube;

        let knots = [0.0, 0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 8.0];
        let pc = NurbsCurve2::new(
            KnotVector::clamped(knots.to_vec(), 1).unwrap(),
            (0..9)
                .map(|k| Point2::new(0.1 + 0.1 * k as f64, 0.5))
                .collect(),
            vec![geom_core::Real::one(); 9],
        )
        .unwrap();
        let wide = chart_tube(
            &pc,
            (0.25, 0.25),
            [None, None],
            crate::ssi::ChartLayout::Runs,
        )
        .expect("certified hulls");
        let ends: Vec<(f64, f64)> = wide.iter().map(|w| w.ends).collect();
        assert_eq!(
            ends,
            [(0.0, 2.0), (2.0, 4.0), (4.0, 6.0), (6.0, 8.0)],
            "runs of two spans at a pad of 0.25"
        );
        let first = wide[0];
        assert!(
            (first.rect.u.0 - (0.1 - 0.25)).abs() < 1e-12
                && (first.rect.u.1 - (0.3 + 0.25)).abs() < 1e-12
                && (first.rect.v.0 - 0.25).abs() < 1e-12
                && (first.rect.v.1 - 0.75).abs() < 1e-12
                && first.mid == 1.0,
            "the first window is its two spans' hull widened by the pad: {:?} mid {}",
            first.rect,
            first.mid
        );
        let narrow = chart_tube(
            &pc,
            (0.05, 0.05),
            [None, None],
            crate::ssi::ChartLayout::Runs,
        )
        .expect("certified hulls");
        assert_eq!(
            narrow.iter().map(|w| w.ends).collect::<Vec<_>>(),
            (0..8)
                .map(|k| (f64::from(k), f64::from(k + 1)))
                .collect::<Vec<_>>(),
            "a span wider than its pad is a window alone"
        );
    }

    /// **A run is cut along both axes, each against the pad graded for
    /// its own hull.** A linear pcurve of nine spans, each `(0.1, 0.05)`,
    /// ending at a node whose box holds the last, at pads `(0.5, 0.15)`:
    ///
    /// - the first two spans make a run (`(0.2, 0.1)`, within the graded
    ///   pads there), and the third would take its `v` extent to `0.15`,
    ///   past the `v` pad graded for that hull, so the cut is `v`'s alone
    ///   at the second window: `u` alone would let it hold two spans;
    /// - toward the node every pad is graded below the run of two the
    ///   ungraded pads would let through, so each span is a window alone;
    /// - the first window's pads are the ones graded for its run's hull,
    ///   [`NODE_PAD_SHARE`] times that hull's distance from the node in
    ///   pads, not its first span's.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::cast_precision_loss)]
    fn a_run_is_cut_along_both_axes_at_its_own_graded_pad() {
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;

        use super::{NODE_PAD_SHARE, chart_tube};

        let knots: Vec<f64> = [0.0]
            .into_iter()
            .chain((0..=9).map(f64::from))
            .chain([9.0])
            .collect();
        let pc = NurbsCurve2::new(
            KnotVector::clamped(knots, 1).unwrap(),
            (0..10)
                .map(|k| Point2::new(0.1 * k as f64, 0.05 * k as f64))
                .collect(),
            vec![geom_core::Real::one(); 10],
        )
        .unwrap();
        let pad = (0.5, 0.15);
        let ws = chart_tube(
            &pc,
            pad,
            [None, Some((0.11, 0.06))],
            crate::ssi::ChartLayout::Runs,
        )
        .expect("certified hulls");
        let ends: Vec<(f64, f64)> = ws.iter().map(|w| w.ends).collect();
        let mut want = vec![(0.0, 2.0)];
        want.extend((2..9).map(|k| (f64::from(k), f64::from(k + 1))));
        assert_eq!(
            ends, want,
            "one run of two, then a window per span toward the node"
        );
        assert!(ws[ws.len() - 1].node && ws.iter().rev().skip(1).all(|w| !w.node));
        // The run's hull [0, 0.2] × [0, 0.1], the node at (0.9, 0.45).
        let share = NODE_PAD_SHARE * libm::hypot((0.9 - 0.2) / pad.0, (0.45 - 0.1) / pad.1);
        let (pu, pv) = (pad.0 * share, pad.1 * share);
        let r = ws[0].rect;
        assert!(
            (r.u.0 + pu).abs() < 1e-12
                && (r.u.1 - (0.2 + pu)).abs() < 1e-12
                && (r.v.0 + pv).abs() < 1e-12
                && (r.v.1 - (0.1 + pv)).abs() < 1e-12,
            "the first window is its run's hull widened by the pads graded for that hull: \
             {r:?}, pads ({pu}, {pv})"
        );
    }

    /// **The chain covers, joins and grades every window, over random
    /// polylines.** Four thousand pseudo-random degree-1 pcurves, with
    /// random per-axis pads and node ends: the windows' parameter ends
    /// abut and cover the pcurve; a node's box is one span; every window
    /// holds each of its spans' hulls; a run's hull is within
    /// [`RUN_EXTENT_PADS`] of the pads it is widened by; and each
    /// window's pad, in pads, is at most [`NODE_PAD_SHARE`] of its run
    /// hull's distance from each node (D9).
    #[test]
    #[allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn the_chain_covers_joins_and_grades_each_window_over_random_polylines() {
        use geom::NurbsCurve2;
        use geom_core::Point2;
        use geom_core::spline::KnotVector;

        use super::{NODE_PAD_SHARE, RUN_EXTENT_PADS, UvRect, chart_tube, pcurve_end, span_hulls};

        let mut s = 0x9E37_79B9_7F4A_7C15_u64;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut cases, mut multi, mut graded_multi) = (0, 0, 0);
        for _ in 0..4000 {
            let n = 2 + (rnd() * 60.0) as usize;
            let step = 10f64.powf(-3.0 * rnd());
            let mut pts = vec![(rnd(), rnd())];
            let mut dir = rnd() * core::f64::consts::TAU;
            for _ in 0..n {
                dir += (rnd() - 0.5) * 1.5;
                let l = step * (0.2 + rnd());
                let p = *pts.last().unwrap();
                pts.push((p.0 + l * dir.cos(), p.1 + l * dir.sin()));
            }
            let mut knots = vec![0.0, 0.0];
            let mut t = 0.0;
            for _ in 1..n {
                t += 0.1 + rnd();
                knots.push(t);
            }
            t += 0.5;
            knots.extend([t, t]);
            let pc = NurbsCurve2::new(
                KnotVector::clamped(knots, 1).unwrap(),
                pts.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
                vec![1.0_f64; n + 1],
            )
            .unwrap();
            let pad = (
                step * 10f64.powf(2.0 * rnd() - 0.5),
                step * 10f64.powf(2.0 * rnd() - 0.5),
            );
            let r = [rnd(), rnd(), rnd(), rnd(), rnd(), rnd()];
            let nodes = [
                (r[0] < 0.3).then(|| (step * (1.5 + r[1]), step * (1.5 + r[2]))),
                (r[3] < 0.3).then(|| (step * (1.5 + r[4]), step * (1.5 + r[5]))),
            ];
            let (_, hulls) = span_hulls(&pc).unwrap();
            let Some(ws) = chart_tube(&pc, pad, nodes, crate::ssi::ChartLayout::Runs) else {
                continue;
            };
            cases += 1;
            assert_eq!(ws[0].ends.0, hulls[0].ends.0);
            assert_eq!(ws[ws.len() - 1].ends.1, hulls[hulls.len() - 1].ends.1);
            for w in ws.windows(2) {
                assert_eq!(w[0].ends.1, w[1].ends.0, "ends abut");
            }
            let inside = |r: UvRect, h: UvRect| {
                r.u.0 <= h.u.0 && h.u.1 <= r.u.1 && r.v.0 <= h.v.0 && h.v.1 <= r.v.1
            };
            let centres = [0, 1].map(|e| nodes[e].and_then(|_| pcurve_end(&pc, &hulls, e)));
            for (k, w) in ws.iter().enumerate() {
                let members: Vec<_> = hulls
                    .iter()
                    .filter(|h| w.ends.0 <= h.ends.0 && h.ends.1 <= w.ends.1)
                    .collect();
                assert!(!members.is_empty());
                if w.node {
                    assert!(k == 0 || k == ws.len() - 1);
                    assert_eq!(members.len(), 1, "a node box is one span");
                    continue;
                }
                if members.len() > 1 {
                    multi += 1;
                }
                let hull = members.iter().map(|h| h.hull).reduce(UvRect::join).unwrap();
                for h in &members {
                    assert!(
                        inside(w.rect, h.hull),
                        "a window holds each of its spans' hulls"
                    );
                }
                // The pads actually applied, per axis.
                let (pu, pv) = (hull.u.0 - w.rect.u.0, hull.v.0 - w.rect.v.0);
                assert!(pu <= pad.0 * (1.0 + 1e-12) && pv <= pad.1 * (1.0 + 1e-12));
                if members.len() > 1 {
                    assert!(
                        hull.u.1 - hull.u.0 <= RUN_EXTENT_PADS * pu * (1.0 + 1e-9)
                            && hull.v.1 - hull.v.0 <= RUN_EXTENT_PADS * pv * (1.0 + 1e-9),
                        "a run's hull is within its own graded pads: {hull:?}, ({pu}, {pv})"
                    );
                }
                let gap = |(lo, hi): (f64, f64), c: f64| (lo - c).max(c - hi).max(0.0);
                for c in centres.iter().flatten() {
                    let d = libm::hypot(gap(hull.u, c.0) / pad.0, gap(hull.v, c.1) / pad.1);
                    assert!(
                        pu / pad.0 <= NODE_PAD_SHARE * d * (1.0 + 1e-9),
                        "the D9 share per window: {} > {NODE_PAD_SHARE} of {d}",
                        pu / pad.0
                    );
                    if members.len() > 1 {
                        graded_multi += 1;
                    }
                }
            }
        }
        assert!(
            cases > 1000 && multi > 1000 && graded_multi > 100,
            "the draw reaches runs and graded runs: {cases} cases, {multi} runs, \
             {graded_multi} graded"
        );
    }

    /// **The chart tube is recorded per axis, as proved, and accounting
    /// banks the probe's windows.** One plane × NURBS run on an extruded
    /// wall whose section is slower than its 3 m extrusion, refined along
    /// `u` so a tube window narrower than the domain reads narrower
    /// derivative boxes (on a one-span wall the boxes are the span's
    /// whatever the pad, and along an extrusion `S_v` is constant, so
    /// only the `u` pad can move the margin). Per certified branch:
    ///
    /// - the recorded pad is the rung over each axis's OWN speed, bit for
    ///   bit, and the probe re-run at that pad returns the margin and box
    ///   count the certificate holds — while the probe at the max-folded
    ///   pad returns another margin, so the agreement is about the pad;
    /// - the slower axis's pad is wider than the max-folded pad that
    ///   accounting used to bank on both axes;
    /// - the windows accounting banks are [`chart_tube`] at the
    ///   recorded pad, bit for bit.
    ///
    /// ε-invariant: the band is fixed, so the env row does not move it.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    fn the_chart_tube_records_its_per_axis_pad_and_accounting_banks_its_windows() {
        use geom::{NurbsSurface, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Band, Point3, Vec3};

        use super::{Box3, ChainRead, Interval, NurbsBoxes, SsiTube, chart_tube, probe_tube_chart};
        use crate::ssi::{ChartedNurbs, SsiDomain, branch_chart_tubes, plane_nurbs_ssi};

        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut control = Vec::with_capacity(8);
        for (x, y) in [(0.0, 0.0), (0.35, 0.14), (0.70, 0.24), (1.05, 0.30)] {
            control.push(Point3::new(x, y, 0.0));
            control.push(Point3::new(x, y, 3.0));
        }
        let wall = NurbsSurface::new(
            geom_core::spline::Knots::from(ku).fixture_at(geom_core::Real::from_f64),
            geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
            control,
            vec![geom_core::Real::one(); 8],
        )
        .unwrap()
        .refine_knots_u(&(1..16).map(|k| f64::from(k) / 16.0).collect::<Vec<_>>())
        .unwrap();
        let n = Vec3::new(0.0, 0.25, 1.0);
        let n = n / n.norm();
        let u = Vec3::new(1.0, 0.0, 0.0);
        let u = (u - n * u.dot(n)) / (u - n * u.dot(n)).norm();
        let origin = Point3::new(0.0, 0.0, 0.4);
        let plane = Surface::Plane {
            frame: geom::Frame::new(origin, n, u),
        };
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.0, 0.4),
            half_extent: 2.0,
            extent: 1.5,
            floor_scale: 1.0,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();

        let speeds = ChartedNurbs::mint(&wall).unwrap().speeds();
        let (su, sv) = (speeds.u.get(), speeds.v.get());
        assert!(
            su < sv,
            "FIXTURE: the section is shorter than the 3 m extrusion, so u is the \
             slower axis (su {su:e}, sv {sv:e})"
        );
        let out = plane_nurbs_ssi(&plane, &wall, domain, band).expect("the wall certifies");
        assert!(!out.branches.is_empty(), "FIXTURE: the plane cuts the wall");
        for (i, b) in out.branches.iter().enumerate() {
            let SsiTube::Chart {
                rung,
                pad_u,
                pad_v,
                nodes,
                layout,
            } = b.certificate().tube
            else {
                panic!(
                    "branch {i}: the plane × NURBS arm proved {:?}",
                    b.certificate().tube
                );
            };
            let pc = b
                .pcurve_b
                .as_ref()
                .expect("the 1×2 arm fits the wall's pcurve");

            // The recorded pad is the rung over each axis's own speed.
            let want = (rung / su, rung / sv);
            assert_eq!(
                (pad_u.to_bits(), pad_v.to_bits()),
                (want.0.to_bits(), want.1.to_bits()),
                "branch {i}: recorded pad ({pad_u:e}, {pad_v:e}), rung {rung:e} over the \
                 axis speeds gives ({:e}, {:e})",
                want.0,
                want.1
            );
            // ... and it is the pad the probe proved over.
            let carrier = &*b.net();
            let (t0, t1) = carrier.domain();
            let ends = [t0, t1].map(|t| {
                let p = carrier.eval(t);
                let i = |c: f64| Interval::from_bounds(c, c);
                Box3 {
                    x: i(p.x),
                    y: i(p.y),
                    z: i(p.z),
                }
            });
            let ends = (ends, band);
            let probe = probe_tube_chart(
                pc,
                &NurbsBoxes::new(&wall),
                &crate::ssi::residual::ImplicitForm::of(&plane).unwrap(),
                (rung, (pad_u, pad_v), nodes, layout),
                ends,
                ChainRead::Whole,
            )
            .unwrap()
            .expect("the recorded pad probes");
            assert_eq!(
                probe.one_arc,
                Some(Ok(())),
                "branch {i}: the recorded pad's chain is not one arc"
            );
            let (Some(margin), boxes) = (
                probe
                    .clearance
                    .and_then(crate::ssi::enclose::Clearance::clear),
                probe.boxes,
            ) else {
                panic!("branch {i}: the recorded pad proved one arc with no clearance");
            };
            // The recorded number is the clearance at the extent, rounded
            // down.
            let exact = |x: f64| Interval::from_bounds(x, x);
            let levered = (exact(domain.extent) * exact(margin)).lo();
            assert_eq!(
                (levered.to_bits(), boxes),
                (
                    b.certificate().tube_transversality.to_bits(),
                    b.certificate().tube_boxes
                ),
                "branch {i}: the probe at the recorded pad is not the certificate's"
            );
            let folded = rung / su.max(sv);
            let at_fold = probe_tube_chart(
                pc,
                &NurbsBoxes::new(&wall),
                &crate::ssi::residual::ImplicitForm::of(&plane).unwrap(),
                (rung, (folded, folded), nodes, layout),
                ends,
                ChainRead::Whole,
            )
            .unwrap();
            assert!(
                at_fold.is_none_or(|c| {
                    c.clearance
                        .and_then(crate::ssi::enclose::Clearance::clear)
                        .map(f64::to_bits)
                        != Some(margin.to_bits())
                }),
                "FIXTURE: branch {i}'s margin does not depend on the pad, so the \
                 agreement above says nothing about which pad was probed"
            );

            // The slower axis is padded wider than the max-fold pad.
            assert!(
                pad_u > folded && pad_v.to_bits() == folded.to_bits(),
                "branch {i}: per-axis pad ({pad_u:e}, {pad_v:e}) against the max-fold \
                 pad {folded:e}: the slower axis (u) must be wider"
            );

            // Accounting banks the probe's windows, bit for bit.
            let probed: Vec<_> = chart_tube(pc, (pad_u, pad_v), [None, None], layout)
                .expect("a certified pcurve's hulls are certified")
                .into_iter()
                .map(|w| w.rect)
                .collect();
            let banked = branch_chart_tubes(b);
            let bits = |r: &[crate::ssi::exhaust::UvRect]| -> Vec<[u64; 4]> {
                r.iter()
                    .map(|w| [w.u.0, w.u.1, w.v.0, w.v.1].map(f64::to_bits))
                    .collect()
            };
            assert!(
                !banked.is_empty(),
                "branch {i}: accounting banked no window"
            );
            assert_eq!(
                bits(&banked),
                bits(&probed),
                "branch {i}: accounting banked other windows than limb 3 proved over"
            );
        }
    }

    /// A ladder over `extent` 1 at ε = 1e-9 whose first (widest) rung
    /// reads `first` and every narrower one `rest`.
    #[allow(clippy::unwrap_used)]
    fn ladder_of(
        first: (super::Clearance, Option<Result<(), super::Shortfall>>),
        rest: (super::Clearance, Option<Result<(), super::Shortfall>>),
    ) -> Result<(super::Rung, f64), crate::ssi::SsiError> {
        use super::{Rung, SsiTube, limb_three};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let mut widest = true;
        limb_three((1.0, 1.0), band, |radius| {
            let (clearance, one_arc) = if widest { first } else { rest };
            widest = false;
            Ok(Some(Rung {
                tube: SsiTube::Spatial {
                    radius,
                    narrow: None,
                    nodes: [None, None],
                },
                clearance: Some(clearance),
                boxes: 4,
                one_arc,
                stop: None,
                cut_short: false,
                refused_window: None,
            }))
        })
    }

    /// **A graph whose one-arc proof did not run is not proved.** Every
    /// rung zero-free with no proof recorded refuses as undecided, never
    /// certifies. Red under the ladder taking a zero-free rung with no
    /// proof as proved.
    #[test]
    fn a_graph_with_no_proof_is_not_proved_one_arc() {
        let got = ladder_of((clear(), None), (clear(), None));
        assert!(
            matches!(
                got,
                Err(crate::ssi::SsiError::TubeNotOneArc {
                    cause: crate::ssi::OneArcRefusal::Undecided(_),
                    ..
                })
            ),
            "{got:?}"
        );
    }

    /// The rungs a chart ladder over `extent` 1 at ε = 1e-9 reads whole,
    /// each with its layout, and its answer. A rung lays one window as
    /// wide as itself, whose piece is refused above `upto`; `refuses`
    /// answers for that window alone.
    #[allow(clippy::unwrap_used, clippy::type_complexity)]
    fn chart_ladder_of(
        upto: f64,
        refuses: impl Fn(f64) -> bool,
    ) -> (
        Vec<(f64, crate::ssi::ChartLayout)>,
        Result<(super::Rung, f64), crate::ssi::SsiError>,
    ) {
        use super::{ChartWindow, Rung, Shortfall, SsiTube, UvRect, chart_ladder};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let window = |w: f64| ChartWindow {
            rect: UvRect {
                u: (0.0, w),
                v: (0.0, 1.0),
            },
            hull: UvRect {
                u: (0.0, 0.0),
                v: (0.0, 1.0),
            },
            mid: 0.5,
            ends: (0.0, 1.0),
            node: false,
        };
        let mut read = Vec::new();
        let got = chart_ladder(
            (1.0, 1.0),
            band,
            |radius, _| Some(vec![window(radius)]),
            |w| refuses(w.rect.u.1),
            |radius, layout, _| {
                read.push((radius, layout));
                let refused = radius > upto;
                Ok(Some(Rung {
                    tube: SsiTube::Spatial {
                        radius,
                        narrow: None,
                        nodes: [None, None],
                    },
                    clearance: Some(clear()),
                    boxes: 1,
                    one_arc: Some(if refused {
                        Err(Shortfall::Undecided)
                    } else {
                        Ok(())
                    }),
                    stop: None,
                    cut_short: false,
                    refused_window: refused.then(|| window(radius)),
                }))
            },
        );
        (read, got)
    }

    /// **A rung whose window is refused is passed by, and what is taken
    /// does not change**: with the window asked alone the ladder reads
    /// its widest rung and the one it takes; with it never refused alone,
    /// every rung down to that one, and takes the same. Red against a
    /// ladder that reads every rung whole, and one that passes by a rung
    /// it would have taken.
    #[test]
    #[allow(clippy::panic)]
    fn a_ladder_passes_by_a_refused_window() {
        let (every, plain) = chart_ladder_of(1e-3, |_| false);
        let (few, got) = chart_ladder_of(1e-3, |w| w > 1e-3);
        assert!(every.len() > 3, "FIXTURE: {every:?}");
        assert_eq!(few, [every[0], every[every.len() - 1]]);
        let radius = |got: Result<(super::Rung, f64), _>| match got.map(|(rung, _)| rung.tube) {
            Ok(crate::ssi::SsiTube::Spatial { radius, .. }) => radius,
            other => panic!("the ladder takes a rung: {other:?}"),
        };
        assert_eq!(radius(got).to_bits(), radius(plain).to_bits());
    }

    /// **A ladder with nothing to take reports its narrowest rung**, read
    /// whole on each layout, though its window was refused alone. Red
    /// against a refusal that speaks from the widest rung, or from none.
    #[test]
    fn a_ladder_of_refused_windows_reads_its_narrowest_rung() {
        use crate::ssi::{ChartLayout, OneArcRefusal, SsiError};
        let (every, _) = chart_ladder_of(0.0, |_| false);
        let (few, got) = chart_ladder_of(0.0, |_| true);
        let narrowest = every[every.len() - 1].0;
        assert_eq!(
            few,
            [
                every[0],
                (narrowest, ChartLayout::Runs),
                (narrowest, ChartLayout::Spans)
            ]
        );
        assert!(
            matches!(
                got,
                Err(SsiError::TubeNotOneArc {
                    rungs: 1,
                    cause: OneArcRefusal::Undecided(_)
                })
            ),
            "{got:?}"
        );
    }

    /// A clearance well past the band.
    fn clear() -> super::Clearance {
        super::Clearance::Clear(geom_core::Interval::from_bounds(0.5, 0.5))
    }

    /// A straddling enclosure whose ends lie past the band either side.
    fn straddle() -> super::Clearance {
        super::Clearance::Straddles(geom_core::Interval::from_bounds(-0.5, 0.5))
    }

    /// **The narrowest rung speaks.** A wide rung that is a graph but
    /// not one arc, and narrower rungs that all straddle: the straddle is
    /// the more specific reading of the same carrier, and its verdict is
    /// the refusal — undecided, since an enclosure that holds zero proves
    /// nothing, its margin the enclosure levered. Red under a straddle
    /// read as a measured margin of zero, which decides `Zero` and
    /// refuses `TubeStraddles`.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn a_narrower_straddle_speaks_over_a_wider_rung_not_one_arc() {
        use super::Shortfall;
        use geom_core::MarginDiag;
        let got = ladder_of(
            (clear(), Some(Err(Shortfall::Count(4)))),
            (straddle(), None),
        );
        let Err(crate::ssi::SsiError::CertificateEscalated {
            limb: crate::ssi::SsiLimb::Tube,
            cause,
        }) = got
        else {
            panic!("a straddle is not decided: {got:?}");
        };
        assert_eq!(
            (cause.margin, cause.predicate, cause.terminal_sliver),
            (
                MarginDiag::enclosure(-0.5, 0.5),
                crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddle.erased(),
                false
            ),
            "the escalation carries the straddling enclosure: {cause:?}"
        );
    }

    /// The mirror: a wide rung that straddles, and narrower ones that are
    /// graphs but not one arc. The refusal is `TubeNotOneArc`, counting
    /// those rungs, with the narrowest's cause.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_narrower_rung_not_one_arc_speaks_over_a_wider_straddle() {
        use super::{OneArcRefusal, Shortfall, tube_ladder};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let rungs = tube_ladder(1.0, band).count() as u32;
        let got = ladder_of(
            (straddle(), None),
            (clear(), Some(Err(Shortfall::Unlinked))),
        );
        assert!(
            matches!(
                got,
                Err(crate::ssi::SsiError::TubeNotOneArc {
                    rungs: r,
                    cause: OneArcRefusal::Unlinked,
                }) if r == rungs - 1
            ),
            "{got:?}"
        );
    }

    /// A walk that resolved nothing escalates through the funnel, with
    /// the unreadable margin it read.
    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn an_undecided_walk_escalates_through_the_funnel() {
        use super::{OneArcRefusal, Shortfall};
        let got = ladder_of(
            (clear(), Some(Err(Shortfall::Undecided))),
            (clear(), Some(Err(Shortfall::Undecided))),
        );
        let Err(crate::ssi::SsiError::TubeNotOneArc {
            cause: OneArcRefusal::Undecided(cause),
            ..
        }) = got
        else {
            panic!("{got:?}");
        };
        assert!(cause.margin.is_invalid(), "{cause:?}");
    }

    /// **A ladder whose rungs are each cut short reads one whole, its
    /// narrowest, and refuses with what that rung found**, and one cut
    /// short above a rung that certifies reads none whole. Red against the
    /// refusal read off the widest rung, and against every rung read whole.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_ladder_of_rungs_cut_short_reads_its_narrowest_whole() {
        use super::{
            ChainRead, OneArcRefusal, Probed, Rung, Shortfall, SsiTube, climb_tube, tube_ladder,
        };
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let ladder: Vec<f64> = tube_ladder(1.0, band).collect();
        let narrowest = ladder[ladder.len() - 1];
        let climb = |certifies_at: Option<f64>| {
            let mut whole = Vec::new();
            let got = climb_tube((1.0, 1.0), band, ChainRead::ToRefusal, |radius, read| {
                let tube = SsiTube::Spatial {
                    radius,
                    narrow: None,
                    nodes: [None, None],
                };
                let proved = certifies_at == Some(radius);
                if read == ChainRead::ToRefusal && !proved {
                    return Ok(Probed::PassedBy);
                }
                if read == ChainRead::Whole {
                    whole.push(radius);
                }
                let short = if radius == narrowest {
                    Shortfall::EndUndecided(1)
                } else {
                    Shortfall::Unlinked
                };
                Ok(Probed::Read(Some(Rung {
                    clearance: Some(clear()),
                    one_arc: Some(if proved { Ok(()) } else { Err(short) }),
                    ..Rung::unmeasured(tube)
                })))
            });
            (got, whole)
        };
        let (got, whole) = climb(None);
        assert_eq!(whole, [narrowest]);
        assert!(
            matches!(
                got,
                Err(crate::ssi::SsiError::TubeNotOneArc {
                    rungs: 1,
                    cause: OneArcRefusal::EndUndecided { end: 1, .. },
                })
            ),
            "{got:?}"
        );
        let (got, whole) = climb(Some(ladder[3]));
        assert!(
            matches!(&got, Ok((r, _)) if matches!(r.tube, SsiTube::Spatial { radius, .. } if radius == ladder[3])),
            "{got:?}"
        );
        assert!(whole.is_empty(), "{whole:?}");
    }

    /// **A rung that answers between rungs cut short is the refusal where no
    /// narrower one answers**: of a ladder whose rungs are cut short but for
    /// the third, which counts four boundary zeros, and whose narrower rungs
    /// answer nothing read whole, the refusal is the third's, the two wider
    /// are never read whole, and each narrower one is, from the narrowest up.
    /// Red against the wider rungs kept past one that answered: the ladder
    /// then refuses with what the second found.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_rung_that_answers_between_rungs_cut_short_is_the_refusal() {
        use super::{
            ChainRead, OneArcRefusal, Probed, Rung, Shortfall, SsiTube, climb_tube, tube_ladder,
        };
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let ladder: Vec<f64> = tube_ladder(1.0, band).collect();
        let answers = ladder[2];
        let mut whole = Vec::new();
        let got = climb_tube((1.0, 1.0), band, ChainRead::ToRefusal, |radius, read| {
            let tube = SsiTube::Spatial {
                radius,
                narrow: None,
                nodes: [None, None],
            };
            if radius != answers && read == ChainRead::ToRefusal {
                return Ok(Probed::PassedBy);
            }
            if read == ChainRead::Whole {
                whole.push(radius);
            }
            if radius < answers {
                return Ok(Probed::Read(None));
            }
            let found = if radius == answers {
                Shortfall::Count(4)
            } else {
                Shortfall::Unlinked
            };
            Ok(Probed::Read(Some(Rung {
                clearance: Some(clear()),
                one_arc: Some(Err(found)),
                ..Rung::unmeasured(tube)
            })))
        });
        assert!(
            matches!(
                got,
                Err(crate::ssi::SsiError::TubeNotOneArc {
                    rungs: 1,
                    cause: OneArcRefusal::Count { solutions: 4 },
                })
            ),
            "{got:?}"
        );
        let narrower: Vec<f64> = ladder[3..].iter().rev().copied().collect();
        assert_eq!(whole, narrower);
    }

    /// **A rung over an image cut at a seam is cut short where either piece
    /// is**: two pieces, each a graph read whole, one of them cut short at
    /// its first refusal. The ladder reads its narrowest rung whole and
    /// refuses with what that piece found. Red against a joined rung that
    /// forgets either piece was cut short, which counts the rung as one that
    /// measured nothing.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_rung_over_two_pieces_is_cut_short_where_either_is() {
        use super::{
            ChainRead, OneArcRefusal, Probed, Rung, Shortfall, SsiTube, climb_tube, one_rung,
        };
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        for refusing in [0, 1] {
            let mut whole = 0;
            let got = climb_tube((1.0, 1.0), band, ChainRead::ToRefusal, |radius, read| {
                let tube = || SsiTube::Spatial {
                    radius,
                    narrow: None,
                    nodes: [None, None],
                };
                whole += u32::from(read == ChainRead::Whole);
                one_rung(0..2, |piece| {
                    if piece == refusing && read == ChainRead::ToRefusal {
                        return Ok(Some(Rung::cut_short(tube())));
                    }
                    Ok(Some(Rung {
                        clearance: Some(clear()),
                        one_arc: Some(if piece == refusing {
                            Err(Shortfall::Count(4))
                        } else {
                            Ok(())
                        }),
                        ..Rung::unmeasured(tube())
                    }))
                })
                .map(Probed::of)
            });
            assert!(
                matches!(
                    got,
                    Err(crate::ssi::SsiError::TubeNotOneArc {
                        rungs: 1,
                        cause: OneArcRefusal::Count { solutions: 4 },
                    })
                ),
                "piece {refusing}: {got:?}"
            );
            assert_eq!(whole, 1, "piece {refusing}");
        }
    }

    /// **A ladder answers what reading every rung whole answers**, over
    /// two thousand pseudo-random ladders of both layouts: a rung is
    /// silent, unmeasured, a straddle, a graph refused, or proved, and one
    /// not proved may be cut short where it is asked to its first refusal,
    /// may name the window that refused it, and may have its window refused
    /// alone. The proof and the refusal are those of the ladder no rung of
    /// which is cut short or passed by, but for the count of rungs. Red
    /// against a rung passed by not read back whole, against one read back
    /// that is wider than the narrowest that answered, against a rung cut
    /// short read as one that measured nothing, and against a window taken
    /// for the last one refused by its rect alone.
    #[test]
    #[allow(clippy::unwrap_used, clippy::cast_precision_loss)]
    fn a_ladder_answers_what_reading_every_rung_whole_answers() {
        use super::{
            ChainRead, ChartLayout, ChartWindow, Clearance, Rung, Shortfall, SsiTube, UvRect,
            chart_ladder, tube_ladder,
        };
        use crate::ssi::SsiError;
        use geom_core::Interval;
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let ladder: Vec<f64> = tube_ladder(1.0, band).collect();
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut roll = |n: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % n
        };
        // How the ladders ended, for the fixture's own reach.
        let mut ended = [0u32; 4];
        for case in 0..2_000 {
            // Of each rung of each layout: what it is read whole, whether it
            // is cut short, names its window, and has it refused alone. A
            // rung is proved in one ladder of three, so that many run out.
            let proves = roll(3) == 0;
            let silent = roll(4) == 0;
            let rungs: Vec<[u64; 4]> = (0..2 * ladder.len())
                .map(|_| {
                    let kind = match roll(16) {
                        0 if proves => 4,
                        _ if silent => roll(2),
                        k => k % 4,
                    };
                    let open = u64::from(kind != 4);
                    [kind, open * roll(2), open * roll(2), open * roll(2)]
                })
                .collect();
            let at = |radius: f64, layout| {
                let k = ladder.iter().position(|r| *r == radius).unwrap();
                k + ladder.len() * usize::from(layout == ChartLayout::Spans)
            };
            // A window whose hull names its rung: two rungs share a rect.
            let upto = |u: usize| UvRect {
                u: (0.0, 1.0 + u as f64),
                v: (0.0, 1.0),
            };
            let window = |k: usize| ChartWindow {
                rect: upto(k / 2),
                hull: upto(k),
                mid: 0.5,
                ends: (0.0, 1.0),
                node: false,
            };
            let climb = |whole: bool| {
                chart_ladder(
                    (1.0, 1.0),
                    band,
                    |radius, layout| Some(vec![window(at(radius, layout))]),
                    |w| {
                        !whole
                            && (0..rungs.len())
                                .any(|k| window(k).hull == w.hull && rungs[k][3] == 1)
                    },
                    |radius, layout, read| {
                        let k = at(radius, layout);
                        let [kind, cut, named, _] = rungs[k];
                        let tube = SsiTube::Spatial {
                            radius,
                            narrow: None,
                            nodes: [None, None],
                        };
                        if !whole && read == ChainRead::ToRefusal && cut == 1 {
                            return Ok(Some(Rung::cut_short(tube)));
                        }
                        let own = 1.0 / (2.0 + k as f64);
                        let graph = |one_arc| Rung {
                            clearance: Some(Clearance::Clear(Interval::from_bounds(own, 1.0))),
                            one_arc: Some(one_arc),
                            ..Rung::unmeasured(tube)
                        };
                        Ok(match kind {
                            0 => None,
                            1 => Some(Rung::unmeasured(tube)),
                            2 => Some(Rung {
                                clearance: Some(Clearance::Straddles(Interval::from_bounds(
                                    -own, 1.0,
                                ))),
                                ..Rung::unmeasured(tube)
                            }),
                            3 => Some(Rung {
                                refused_window: (!whole && named == 1).then(|| window(k)),
                                ..graph(Err(Shortfall::Count(k as u32)))
                            }),
                            _ => Some(graph(Ok(()))),
                        })
                    },
                )
                .map(|(rung, t)| (format!("{:?}", rung.tube), t.to_bits()))
                .map_err(|e| match e {
                    SsiError::TubeNotOneArc { cause, .. } => format!("not one arc: {cause:?}"),
                    other => format!("{other:?}"),
                })
            };
            let want = climb(true);
            assert_eq!(climb(false), want, "ladder {case}: {rungs:?}");
            ended[match &want {
                Ok(_) => 0,
                Err(e) if e.starts_with("not one arc") => 1,
                Err(e) if e.starts_with("TubeProbeSilent") => 2,
                Err(_) => 3,
            }] += 1;
        }
        assert!(ended.iter().all(|n| *n > 10), "FIXTURE: {ended:?}");
    }

    /// **A limb-3 refusal is not located, so refinement leaves it
    /// unwrapped.** The fold at slope `c = 800ε`, gap height β = ½ε:
    /// the straight carrier across its gap passes limbs 1 and 2, and on
    /// the chart search's lane its tube is a graph but not one arc. The
    /// refusal is `TubeNotOneArc` with no located interval, which
    /// [`super::super::refine::refine_by_certificate`] returns as it is
    /// rather than as `RefinementExhausted`.
    /// The fold at slope `c = 800ε`, gap height β = ½ε, and the straight
    /// carrier across its gap with its pcurve: `(wall, carrier, pcurve,
    /// plane)`.
    #[allow(clippy::unwrap_used)]
    fn fold_across_its_gap() -> (
        geom::NurbsSurface<f64>,
        geom::NurbsCurve3<f64>,
        geom::NurbsCurve2<f64>,
        geom::Surface<f64>,
    ) {
        use geom::{NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Point2, Point3, Vec3};

        let beta = 0.5e-9;
        let c = 1600.0 * beta;
        let a = 0.28 * c * c / beta;
        let w = beta / c;
        let l = 1.2 * w;
        let (x0, x1) = (-1.5 * w, 1.8 * w);
        let g = |x: f64| c * x + a * x * x;
        let gb = [g(x0), g(x0) + 0.5 * (x1 - x0) * (c + 2.0 * a * x0), g(x1)];
        let k2 = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let (xs, ys) = ([x0, 0.5 * (x0 + x1), x1], [0.0, 0.5 * l, l]);
        let control = (0..9)
            .map(|i| {
                Point3::new(
                    xs[i / 3],
                    ys[i % 3],
                    gb[i / 3] + [0.0, 2.0 * beta, 0.0][i % 3],
                )
            })
            .collect();
        let wall = NurbsSurface::new(k2(), k2(), control, vec![geom_core::Real::one(); 9]).unwrap();
        let k1 = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let carrier = NurbsCurve3::new(
            k1(),
            vec![Point3::new(0.0, 0.0, 0.0), Point3::new(0.0, l, 0.0)],
            vec![geom_core::Real::one(); 2],
        )
        .unwrap();
        let u0 = -x0 / (x1 - x0);
        let pcurve = NurbsCurve2::new(
            k1(),
            vec![Point2::new(u0, 0.0), Point2::new(u0, 1.0)],
            vec![geom_core::Real::one(); 2],
        )
        .unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        (wall, carrier, pcurve, plane)
    }

    #[test]
    #[allow(clippy::unwrap_used, clippy::panic)]
    fn a_limb_three_refusal_on_the_chart_lane_is_not_located() {
        use geom_core::Band;

        use super::{Lane, certify_located};
        use crate::ssi::{ChartedNurbs, SsiError};

        let (wall, carrier, pcurve, plane) = fold_across_its_gap();
        let lane = Lane::Chart {
            partner: &plane,
            wall: ChartedNurbs::mint(&wall).unwrap(),
            pcurve: &pcurve,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let Err(refused) = certify_located(&carrier, lane, 1.0, band, super::Limbs::All) else {
            panic!("the carrier across the gap certified on the search's lane");
        };
        assert!(
            matches!(refused.error, SsiError::TubeNotOneArc { .. }),
            "{:?}",
            refused.error
        );
        assert!(refused.at.is_none(), "limb 3 was located: {:?}", refused.at);
    }

    /// **Limb 3's side arm holds a branch along a side lying on a curved
    /// partner.** The exact quarter cylinder of radius 1 about the `z`
    /// axis, its `u = 0` ruling from `(1, 0, 0)` to `(1, 0, 1)`, against a
    /// cylinder about a `z`-parallel line whose surface passes through
    /// that ruling and crosses the wall there at 60°: the carrier is the
    /// ruling, its pcurve the wall's side. No zero on the side is simple,
    /// so the windows on it hold the side's stretch, read against the
    /// partner's form, or nothing. The partner is read at radius 2 on the
    /// ruling itself; grown by half the band's zero, where its crossing
    /// moves just inside the quarter and the windows' walk reads it; and at
    /// radius 10⁴ through the same ruling at the same angle, whose form
    /// along the side reads past ε raw from its own rounding (`|q|²` near
    /// 10⁸) and within it in metres. Red against the curved side readers
    /// dropped, and against the stretch's `|φ|` read raw against ε.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn the_side_arm_holds_a_branch_along_a_side_on_a_curved_partner() {
        use geom::{NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point2, Point3, Vec3};

        use super::{Lane, certify_located};
        use crate::ssi::ChartedNurbs;

        let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let arc = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 1.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(1.0, 1.0, 1.0),
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 1.0),
        ];
        let wall = NurbsSurface::new(arc, lin(), control, vec![1.0, 1.0, w, w, 1.0, 1.0]).unwrap();
        let carrier = NurbsCurve3::new(
            lin(),
            vec![Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0)],
            vec![1.0; 2],
        )
        .unwrap();
        let pcurve = NurbsCurve2::new(
            lin(),
            vec![Point2::new(0.0, 0.0), Point2::new(0.0, 1.0)],
            vec![1.0; 2],
        )
        .unwrap();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (c, s) = (0.5, 0.75_f64.sqrt());
        for (radius, grow) in [(2.0, 0.0), (2.0, 0.5 * band.zero()), (1.0e4, 0.0)] {
            let partner = Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(1.0 - radius * c, -radius * s, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(radius + grow, geom_core::Tol::witness()),
            };
            let lane = Lane::Chart {
                partner: &partner,
                wall: ChartedNurbs::mint(&wall).unwrap(),
                pcurve: &pcurve,
            };
            let got = certify_located(&carrier, lane, 1.0, band, super::Limbs::All);
            assert!(
                got.is_ok(),
                "the ruling on the partner of radius {radius} grown by {grow:e}: {:?}",
                got.err().map(|e| e.error)
            );
        }
    }

    /// **An operand's cells are built once for its life, not once per
    /// rung**: the mint reads the one-cell fold's speeds, limb 3 walks
    /// its ladder with every rung reading the wall's chart enclosures,
    /// on its own cell and then, that ladder refusing, on the
    /// certificate's grid, and each cell's net is built at most once
    /// over all of it, the wall's own at each of its two readings.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn every_rung_reads_the_operands_one_build_of_each_cell() {
        use geom_core::Band;

        use super::{Lane, certify_located};
        use crate::ssi::ChartedNurbs;
        use crate::ssi::enclose::tests::WHOLE_NETS;

        let (wall, carrier, pcurve, plane) = fold_across_its_gap();
        WHOLE_NETS.with(|n| n.set(0));
        CHART_PROBES.with(|n| n.set(0));
        let wall_op = ChartedNurbs::mint(&wall).unwrap();
        let lane = Lane::Chart {
            partner: &plane,
            wall: wall_op,
            pcurve: &pcurve,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let _ = certify_located(&carrier, lane, 1.0, band, super::Limbs::Tube);
        let rungs = CHART_PROBES.with(core::cell::Cell::get);
        let built = WHOLE_NETS.with(core::cell::Cell::get);
        assert!(
            rungs >= 2,
            "the ladder probed {rungs} rungs: the row reads nothing"
        );
        let cells = crate::edge_nurbs::PXN_WALL_SPANS.pow(2);
        // More than the wall's own cell at its two readings: the grid's
        // cells were read, each at most once.
        assert!(
            (3..=cells + 2).contains(&built),
            "the one-cell wall's net and its {cells} grid cells were built {built} times over \
             {rungs} rungs"
        );
    }

    /// **A refused transversality enclosure is no sliver.** The plane
    /// `y = 0` holds the 45° cone's ruling `x = z`, and the carrier runs
    /// along it into the apex in one span, wider than the apex's widest
    /// cube, so the chain ends at no node (`cube_ends`): the ℝ³ tube
    /// reads every box of its chain, and the box at the apex is off the
    /// cone's gate at every rung, so the ladder answers nothing
    /// (`TubeProbeSilent`, every rung offered), where reading each
    /// refusal as a zero margin reported a straddle at the narrowest
    /// rung. Red if a refused box is read as a zero margin, or if the
    /// cone arm encloses a box holding its apex.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_tube_whose_enclosures_are_refused_answers_no_rung() {
        use super::{Lane, Limbs, Refused, certify_branch, tube_ladder};
        use crate::ssi::{SsiError, SsiOperand};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3, Vec3};
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let carrier = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::new(0.1, 0.0, 0.1), Point3::new(0.0, 0.0, 0.0)],
            vec![1.0; 2],
        )
        .unwrap();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let got = certify_branch(
            &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
            carrier.domain(),
            Lane::AtRest {
                a: &SsiOperand::Analytic(&plane),
                b: &SsiOperand::Analytic(&cone),
                pcurve_a: None,
                pcurve_b: None,
            },
            0.1,
            band,
            Limbs::Tube,
            &mut Refused::default(),
        )
        .map(|_| ());
        #[allow(clippy::cast_possible_truncation)]
        let rungs = tube_ladder(0.1, band).count() as u32;
        assert!(rungs > 0, "the ladder offers rungs");
        assert!(
            matches!(
                got,
                Err(SsiError::TubeProbeSilent { rungs: r, refused }) if r == rungs && refused == rungs
            ),
            "{got:?}"
        );
    }

    /// **A pair that never becomes a graph stops its cover where the
    /// stop rule says, and a sliver's refusal names that stop** (C2), on a ladder of rungs far narrower than the
    /// first cover's boxes.
    ///
    /// - **Held by its padding.** The plane `x = 1/2` touches the wall of
    ///   radius `1/2` along a ruling, and the carrier is a metre of that
    ///   ruling: the graph quantity straddles zero over every box,
    ///   whatever its size, the rung's box about a point of the carrier
    ///   among them. Nothing is halved, and the refusal says so over the
    ///   first cover's 32 boxes.
    /// - **The work bound.** The plane a hair under the crest of the
    ///   torus `(2, 1/2)` crosses it at `2e-4` rad, and the carrier is a
    ///   polygon along the outer circle, running diagonally through its
    ///   boxes. About a point of the carrier the rung's box is a graph,
    ///   but a box is one only once it is some hundredth as wide, so
    ///   every box is halved round after round until the next round
    ///   would pass 2048 halvings: the cover stops at the bound with the
    ///   2048 boxes reached. Its enclosure holds zero and reaches into
    ///   the escalation band, so the narrowest rung escalates as an
    ///   undecided enclosure ([`super::tube_transversality`]) rather than
    ///   refusing as a sliver. A reader's chain at that rung is the cover
    ///   it stopped on.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_pair_that_never_becomes_a_graph_refuses_naming_the_covers_stop() {
        use super::{
            CoverBase, CoverStop, Lane, Limbs, Refused, certify_branch, counted_chain, tube_chain,
            tube_ladder,
        };
        use crate::ssi::{SsiError, SsiOperand};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3, Vec3};
        let upright = |at: Point3<f64>| geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x());
        let band = Band::new(1e-9, 1e-8).unwrap();
        let extent = 1e-6;
        let rungs: Vec<f64> = tube_ladder(extent, band).collect();
        assert!(
            rungs.len() >= 2 && rungs.iter().all(|r| *r < 1e-6),
            "{rungs:?}"
        );
        let narrowest = rungs.last().copied().unwrap();
        let refused = |carrier: &NurbsCurve3<f64>, a: &Surface<f64>, b: &Surface<f64>| {
            certify_branch(
                &geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
                carrier.domain(),
                Lane::AtRest {
                    a: &SsiOperand::Analytic(a),
                    b: &SsiOperand::Analytic(b),
                    pcurve_a: None,
                    pcurve_b: None,
                },
                extent,
                band,
                Limbs::Tube,
                &mut Refused::default(),
            )
            .map(|_| ())
        };
        let first = super::SSI_CERT_SPANS;

        let wall = Surface::Cylinder {
            frame: upright(Point3::origin()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let touching = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.5, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
        };
        let ruling = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![Point3::new(0.5, 0.0, 0.0), Point3::new(0.5, 0.0, 1.0)],
            vec![1.0; 2],
        )
        .unwrap();
        let got = refused(&ruling, &wall, &touching);
        assert!(
            matches!(
                got,
                Err(SsiError::TubeStraddles {
                    boxes,
                    stop: Some(CoverStop::Padding),
                    ..
                }) if boxes as usize == first
            ),
            "held by its padding, nothing halved: {got:?}"
        );

        let (big, small, slope) = (2.0, 0.5, 2e-4_f64);
        let donut = Surface::Torus {
            frame: upright(Point3::origin()),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let height = small * slope.cos();
        let under_the_crest = Surface::Plane {
            frame: upright(Point3::new(0.0, 0.0, height)),
        };
        let rho = big + small * slope.sin();
        let quarter = core::f64::consts::FRAC_PI_4;
        let polygon: Vec<Point3<f64>> = (0..=first)
            .map(|k| {
                let u = quarter + 0.4 * (k as f64 / first as f64 - 0.5);
                Point3::new(rho * u.cos(), rho * u.sin(), height)
            })
            .collect();
        let knots: Vec<f64> = core::iter::once(0.0)
            .chain((0..=first).map(|k| k as f64 / first as f64))
            .chain(core::iter::once(1.0))
            .collect();
        let outer = NurbsCurve3::new(
            KnotVector::clamped(knots, 1).unwrap(),
            polygon,
            vec![1.0; first + 1],
        )
        .unwrap();
        let got = refused(&outer, &donut, &under_the_crest);
        assert!(
            matches!(&got, Err(e) if e.tube_enclosure_undecided()),
            "an enclosure reaching into the escalation band escalates: {got:?}"
        );
        let cover = CoverBase::of(&outer).at((&donut, &under_the_crest), narrowest, [None, None]);
        assert!(
            cover.links.len() == 2048 && cover.stop == Some(CoverStop::Work),
            "halved to the work bound: {} boxes, {:?}",
            cover.links.len(),
            cover.stop
        );
        assert_eq!(
            tube_chain(&outer, (&donut, &under_the_crest), narrowest).len(),
            2048,
            "a reader's chain is the cover the rung stopped on"
        );
        let counted = |boxes| {
            counted_chain(
                &outer,
                (&donut, &under_the_crest),
                (narrowest, boxes),
                [None, None],
            )
        };
        assert!(
            counted(2048).is_some_and(|chain| chain.len() == 2048) && counted(2047).is_none(),
            "a reader takes a recorded rung's chain at its recorded count, or no chain"
        );
        // The bound is by the first cover, past its floor: 256 first
        // boxes are halved sixteen times each, to 4096, not to the
        // floor's 2048.
        let long = 8 * first;
        let polygon: Vec<Point3<f64>> = (0..=long)
            .map(|k| {
                let u = quarter + 0.4 * (k as f64 / long as f64 - 0.5);
                Point3::new(rho * u.cos(), rho * u.sin(), height)
            })
            .collect();
        let knots: Vec<f64> = core::iter::once(0.0)
            .chain((0..=long).map(|k| k as f64 / long as f64))
            .chain(core::iter::once(1.0))
            .collect();
        let longer = NurbsCurve3::new(
            KnotVector::clamped(knots, 1).unwrap(),
            polygon,
            vec![1.0; long + 1],
        )
        .unwrap();
        assert_eq!(
            tube_chain(&longer, (&donut, &under_the_crest), narrowest).len(),
            16 * long,
            "sixteen halvings a first box"
        );
    }

    /// **A link is halved only where it is wider than the rung** (C2).
    /// A polygon along a torus's outer circle under a plane that crosses
    /// it at 0.2 rad, and one of its links, 18.7 mm wide. At a rung of
    /// 19.6 mm and at one of 18.5 mm the link is no graph padded by the
    /// rung, and the rung's box about the carrier's point at its middle
    /// is one. At the first it is not to be halved, being no wider than
    /// the rung; at the second it is.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_link_no_wider_than_its_rung_is_not_halved() {
        use super::{Box3, Clearance, CoverBase, box_graph_margin, is_graph};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        let upright = |at: Point3<f64>| geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x());
        let (big, small, slope) = (2.0, 0.5, 0.2_f64);
        let donut = Surface::Torus {
            frame: upright(Point3::origin()),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let height = small * slope.cos();
        let plane = Surface::Plane {
            frame: upright(Point3::new(0.0, 0.0, height)),
        };
        let rho = big + small * slope.sin();
        let first = super::SSI_CERT_SPANS;
        let polygon: Vec<Point3<f64>> = (0..=first)
            .map(|k| {
                let u = core::f64::consts::FRAC_PI_4 + 0.4 * (k as f64 / first as f64 - 0.5);
                Point3::new(rho * u.cos(), rho * u.sin(), height)
            })
            .collect();
        let knots: Vec<f64> = core::iter::once(0.0)
            .chain((0..=first).map(|k| k as f64 / first as f64))
            .chain(core::iter::once(1.0))
            .collect();
        let outer = NurbsCurve3::new(
            KnotVector::clamped(knots, 1).unwrap(),
            polygon,
            vec![1.0; first + 1],
        )
        .unwrap();
        let base = CoverBase::of(&outer);
        let link = base.links[first / 2];
        let middle = outer.eval(geom::mid_param(link.span.0, link.span.1));
        for (rung, wider) in [(0.0196, false), (0.0185, true)] {
            let padded = box_graph_margin(&donut, &plane, link.raw.pad(rung), link.e);
            let about = box_graph_margin(
                &donut,
                &plane,
                Box3::between(middle, middle).pad(rung),
                link.e,
            );
            assert!(
                matches!(padded, Some(Clearance::Straddles(_)))
                    && is_graph(about)
                    && (link.raw.width() > rung) == wider,
                "rung {rung}: the link, {:e} wide, is no graph ({padded:?}) and the rung's box \
                 about its middle is one ({about:?})",
                link.raw.width()
            );
            assert_eq!(
                base.open(&link, padded, (&donut, &plane), rung),
                wider,
                "rung {rung}: halved exactly where it is wider than the rung"
            );
        }
    }

    /// **Nothing is halved once a rung is lost** (C2). The same torus
    /// and plane, and a polygon whose first eight links are twice as
    /// long as its other thirty-two. At a rung of 19.6 mm every link is
    /// no graph; the long ones are still to halve, and the short ones
    /// near the diagonal, no wider than the rung, are not. One of those
    /// alone loses the rung, so the cover stops as it stands: its chain
    /// is the first cover's forty boxes.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_rung_lost_on_one_link_halves_no_other() {
        use super::{Clearance, CoverBase, box_graph_margin, tube_chain};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Point3, Vec3};
        let upright = |at: Point3<f64>| geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x());
        let (big, small, slope) = (2.0, 0.5, 0.2_f64);
        let donut = Surface::Torus {
            frame: upright(Point3::origin()),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let height = small * slope.cos();
        let plane = Surface::Plane {
            frame: upright(Point3::new(0.0, 0.0, height)),
        };
        let rho = big + small * slope.sin();
        let step = 0.4 / 32.0;
        // Eight links of two steps, then thirty-two of one.
        let angles: Vec<f64> = (0..=8)
            .map(|k| 2.0 * f64::from(k))
            .chain((1..=32).map(|k| 16.0 + f64::from(k)))
            .map(|steps| core::f64::consts::FRAC_PI_4 + step * (steps - 24.0))
            .collect();
        let links = angles.len() - 1;
        let polygon: Vec<Point3<f64>> = angles
            .iter()
            .map(|u| Point3::new(rho * u.cos(), rho * u.sin(), height))
            .collect();
        let knots: Vec<f64> = core::iter::once(0.0)
            .chain((0..=links).map(|k| k as f64 / links as f64))
            .chain(core::iter::once(1.0))
            .collect();
        let outer = NurbsCurve3::new(
            KnotVector::clamped(knots, 1).unwrap(),
            polygon,
            vec![1.0; links + 1],
        )
        .unwrap();
        let rung = 0.0196;
        let base = CoverBase::of(&outer);
        assert_eq!(base.links.len(), 40, "the first cover");
        let open: Vec<bool> = base
            .links
            .iter()
            .map(|l| {
                let clearance = box_graph_margin(&donut, &plane, l.raw.pad(rung), l.e);
                assert!(
                    matches!(clearance, Some(Clearance::Straddles(_))),
                    "every link is no graph at the rung"
                );
                base.open(l, clearance, (&donut, &plane), rung)
            })
            .collect();
        assert!(
            open[..8].iter().all(|o| *o) && open[8..].iter().any(|o| !*o),
            "the long links are still to halve, and some short one is not: {open:?}"
        );
        assert_eq!(
            tube_chain(&outer, (&donut, &plane), rung).len(),
            40,
            "the rung is lost on a short link, and no long one is halved"
        );
    }

    /// **The narrow rung is the narrowest whose chain is proved one
    /// arc** (C2), on a probe that answers by rung. The ladder is read
    /// from its floor up and only below the tube's rung; a rung that is
    /// a graph but not one arc is passed over, as is one with no chain;
    /// the first that is a graph and one arc is taken with its own box
    /// count, and no wider rung is asked. Where none below the tube
    /// proves, the answer is the tube's rung and count.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn the_narrow_rung_is_the_narrowest_whose_chain_is_proved_one_arc() {
        use super::{
            Clearance, NarrowRung, Rung, Shortfall, SsiTube, narrowest_proving, tube_ladder,
        };
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let ladder: Vec<f64> = tube_ladder(1.0, band).collect();
        let n = ladder.len();
        assert!(n >= 8, "a ladder of {n} rungs");
        let (tube, floor, second, third) = (ladder[2], ladder[n - 1], ladder[n - 2], ladder[n - 3]);
        let read = |radius, margin: f64, one_arc, boxes| {
            let i = geom_core::Interval::from_bounds(margin, margin);
            Some(Rung {
                tube: SsiTube::Spatial {
                    radius,
                    narrow: None,
                    nodes: [None, None],
                },
                clearance: Some(if margin > 0.0 {
                    Clearance::Clear(i)
                } else {
                    Clearance::Straddles(i)
                }),
                boxes,
                one_arc,
                stop: None,
                cut_short: false,
                refused_window: None,
            })
        };
        let asked = core::cell::RefCell::new(Vec::new());
        let probe = |radius: f64| {
            asked.borrow_mut().push(radius);
            if radius == floor {
                read(radius, 0.3, Some(Err(Shortfall::Unlinked)), 7)
            } else if radius == second {
                None
            } else if radius == third {
                read(radius, 0.2, Some(Ok(())), 11)
            } else {
                read(radius, 0.5, Some(Ok(())), 13)
            }
        };
        assert_eq!(
            narrowest_proving((1.0, band), (tube, 5), probe),
            NarrowRung {
                rung: third,
                boxes: 11
            },
            "the narrowest rung that is a graph and one arc"
        );
        assert_eq!(
            *asked.borrow(),
            [floor, second, third],
            "read from the floor up, and no further"
        );
        let below = core::cell::RefCell::new(Vec::new());
        let never = |radius: f64| {
            below.borrow_mut().push(radius);
            read(radius, 0.0, None, 9)
        };
        assert_eq!(
            narrowest_proving((1.0, band), (tube, 5), never),
            NarrowRung {
                rung: tube,
                boxes: 5
            },
            "no narrower rung proves: the tube's own rung and count"
        );
        assert!(
            below.borrow().len() == n - 3 && below.borrow().iter().all(|r| *r < tube),
            "only the rungs below the tube's are asked: {:?}",
            below.borrow()
        );
    }

    /// **A tube reads a refused enclosure as no reading**, a straddling
    /// one as the enclosure it is, never a clearance, and a clear one as
    /// the enclosure of its magnitude, its distance from zero first.
    #[test]
    fn the_tube_margin_tells_a_refusal_from_a_straddle() {
        use super::{Clearance, tube_margin};
        use geom_core::Interval;
        use geom_core::interval::certification::Certification;
        assert!(tube_margin(Interval::refused()).is_none(), "refused");
        let straddle = tube_margin(Interval::from_bounds(-1.0, 2.0));
        assert!(
            matches!(straddle, Some(Clearance::Straddles(i)) if (geom_core::test_support::RawEnds::lo(i), geom_core::test_support::RawEnds::hi(i)) == (-1.0, 2.0)),
            "straddle: {straddle:?}"
        );
        let clear = tube_margin(Interval::from_bounds(-3.0, -0.5));
        assert!(
            matches!(clear, Some(Clearance::Clear(i)) if (geom_core::test_support::RawEnds::lo(i), geom_core::test_support::RawEnds::hi(i)) == (0.5, 3.0)),
            "clear: {clear:?}"
        );
    }

    /// **Limb 2's hold of the image to the knot rectangle locates its
    /// refusal on the pieces that escape**: on the flat unit patch, the
    /// quadratic image from `(0.2, 0.5)` to `(0.8, 0.5)` about the control
    /// point `(0.5, −0.5000002)` dips 1e-7 m past `v = 0` around `t = ½`.
    /// The refusal names the pieces over the dip and none off it, so
    /// refinement halves there. Red against a
    /// refusal that records no span, which stops refinement at the first
    /// fit.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    fn the_rectangle_holds_refusal_is_located_on_the_escape() {
        use super::{CHART_HULL, SsiError, chart_domain_limb};
        use geom::{NurbsCurve2, NurbsSurface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point2, Point3};
        let linear = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chart = NurbsSurface::new(
            linear(),
            linear(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let image = NurbsCurve2::new(
            knots.clone(),
            vec![
                Point2::new(0.2, 0.5),
                Point2::new(0.5, -0.5000002),
                Point2::new(0.8, 0.5),
            ],
            vec![1.0; 3],
        )
        .unwrap();
        let band = Band::new(1.0e-10, 1.0e-8).unwrap();
        let mut at = super::Refused::default();
        let escape = super::chart_escape::<f64>(
            (
                &knots,
                &image.certified_weights(),
                &image.certified_coords(),
            ),
            (0.0, 1.0),
            (&chart, super::NetClosure::of(&chart, band)),
            band,
        )
        .unwrap();
        let err = chart_domain_limb::<f64>(&escape, &CHART_HULL, band, &mut at)
            .expect_err("an escape past the band refuses");
        assert!(
            matches!(&err, SsiError::CertificateEscalated { cause, .. } if cause.edge_reach().above),
            "past the band: {err:?}"
        );
        assert!(
            at.spans.iter().any(|r| r.lo <= 0.5 && 0.5 <= r.hi),
            "the dip is located: {:?}",
            at.spans
        );
        assert!(
            at.spans.iter().all(|r| 0.4 < r.lo && r.hi < 0.6),
            "and nothing off it: {:?}",
            at.spans
        );
    }

    /// The flat unit patch `S(u, v) = (u, v, 0)`, with its knots.
    #[allow(clippy::unwrap_used)]
    fn flat_unit_patch() -> (
        geom::NurbsSurface<f64>,
        geom_core::spline::KnotVector,
        geom_core::spline::KnotVector,
    ) {
        use geom_core::Point3;
        let linear =
            || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let patch = geom::NurbsSurface::new(
            linear(),
            linear(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        (patch, linear(), linear())
    }

    /// A tube closed in `u` (its first control row is its last), open in
    /// `v`, with its knots.
    #[allow(clippy::unwrap_used)]
    fn tube_closed_in_u() -> (
        geom::NurbsSurface<f64>,
        geom_core::spline::KnotVector,
        geom_core::spline::KnotVector,
    ) {
        use geom_core::Point3;
        let ku = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2)
                .unwrap()
        };
        let kv = || geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let mut control = Vec::new();
        for (x, y) in [(1.0, 0.0), (-1.0, 2.0), (-1.0, -2.0), (1.0, 0.0)] {
            for z in [0.0, 1.0] {
                control.push(Point3::new(x, y, z));
            }
        }
        let tube = geom::NurbsSurface::new(ku(), kv(), control, vec![1.0; 8]).unwrap();
        (tube, ku(), kv())
    }

    /// The polyline image through `points` at uniform knots on `[0, 1]`,
    /// with its knots.
    #[allow(clippy::unwrap_used, clippy::cast_precision_loss)]
    fn polyline_image(
        points: &[(f64, f64)],
    ) -> (geom::NurbsCurve2<f64>, geom_core::spline::KnotVector) {
        use geom_core::Point2;
        let n = points.len() - 1;
        let mut knots = vec![0.0, 0.0];
        knots.extend((1..n).map(|i| i as f64 / n as f64));
        knots.extend([1.0, 1.0]);
        let knots = geom_core::spline::KnotVector::clamped(knots, 1).unwrap();
        let image = geom::NurbsCurve2::new(
            knots.clone(),
            points.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
            vec![1.0; points.len()],
        )
        .unwrap();
        (image, knots)
    }

    /// Limb 2's hold of `image` to `chart`'s knot rectangle over `span`
    /// on the band `(1e-10, 1e-8)`, with what it left refinement.
    #[allow(clippy::unwrap_used)]
    fn hold_to_rectangle(
        (image, knots): &(geom::NurbsCurve2<f64>, geom_core::spline::KnotVector),
        span: (f64, f64),
        (chart, ..): &(
            geom::NurbsSurface<f64>,
            geom_core::spline::KnotVector,
            geom_core::spline::KnotVector,
        ),
    ) -> (Result<f64, super::SsiError>, super::Refused) {
        let band = geom_core::Band::new(1.0e-10, 1.0e-8).unwrap();
        let mut at = super::Refused::default();
        let read = super::chart_escape::<f64>(
            (knots, &image.certified_weights(), &image.certified_coords()),
            span,
            (chart, super::NetClosure::of(chart, band)),
            band,
        )
        .and_then(|escape| {
            super::chart_domain_limb::<f64>(&escape, &super::CHART_HULL, band, &mut at)
        });
        (read, at)
    }

    /// **An escape through a closed channel is not held and locates
    /// nothing; beside an escape through an open one, the refusal is
    /// located on the open one alone**: on a tube closed in `u`, a
    /// polyline image leaves `u = 1` by 1e-7 around `t = ¼` and `v = 0` by
    /// 1e-7 around `t = ¾`, and its refusal names pieces around `¾` alone. The
    /// same image with its `v` dip lifted inside leaves through the seam
    /// alone: no refusal and no span. On the flat patch, open in `u`,
    /// that escape refuses and is located.
    ///
    /// Red against: a span recorded for every escaping piece whatever its
    /// channel, and a seam escape that refuses.
    #[test]
    #[allow(clippy::panic)]
    fn a_seam_escape_is_not_located_and_an_open_one_beside_it_is() {
        use super::SsiError;
        let tube = tube_closed_in_u();
        let both = polyline_image(&[
            (0.9, 0.5),
            (1.000_000_1, 0.5),
            (0.5, 0.5),
            (0.5, -1e-7),
            (0.5, 0.5),
        ]);
        let (read, at) = hold_to_rectangle(&both, (0.0, 1.0), &tube);
        assert!(
            matches!(&read, Err(SsiError::CertificateEscalated { cause, .. }) if cause.edge_reach().above),
            "the open channel's escape refuses: {read:?}"
        );
        assert!(at.refusal.is_some(), "the refusal is recorded");
        assert!(
            at.spans.iter().any(|r| r.lo <= 0.75 && 0.75 <= r.hi)
                && at.spans.iter().all(|r| 0.69 < r.lo && r.hi < 0.81),
            "the spans cover the v dip alone: {:?}",
            at.spans
        );
        let seam = polyline_image(&[
            (0.9, 0.5),
            (1.000_000_1, 0.5),
            (0.5, 0.5),
            (0.5, 0.1),
            (0.5, 0.5),
        ]);
        let (read, at) = hold_to_rectangle(&seam, (0.0, 1.0), &tube);
        assert!(
            matches!(read, Ok(reach) if reach == 0.0),
            "a seam escape alone is not held: {read:?}"
        );
        assert!(
            at.spans.is_empty() && at.refusal.is_none(),
            "and leaves refinement nothing: {at:?}"
        );
        let (read, at) = hold_to_rectangle(&seam, (0.0, 1.0), &flat_unit_patch());
        assert!(read.is_err(), "open in u, the escape refuses: {read:?}");
        assert!(
            at.spans.iter().any(|r| r.lo <= 0.25 && 0.25 <= r.hi)
                && at.spans.iter().all(|r| 0.1 < r.lo && r.hi < 0.4),
            "the spans cover the u escape alone: {:?}",
            at.spans
        );
    }

    /// **Limb 2 reads a closed chart in its cover past the seam**, as the
    /// row's door does: a carrier on the wall across the seam is bounded,
    /// its feet searched for from the chart's own parameters, and one on
    /// the last arc's extension past it refuses under the hull, located
    /// past the seam.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_closed_operand_is_read_past_its_seam() {
        use crate::pcurve_cache::closed_seam_rows::{band, line, off_the_wall, on_wall, tube};
        let wall = tube();
        let read = |carrier: &geom::Curve3<f64>, image: &geom::NurbsCurve2<f64>| {
            let mut at = super::Refused::default();
            let read = super::chart_limbs(
                carrier,
                (0.0, 1.0),
                image,
                (&wall, super::NetClosure::of(&wall, band())),
                band(),
                &mut at,
            );
            (read, at)
        };
        let (a, b) = ((0.88, 0.2), (1.1, 0.8));
        let (carrier, image) = (on_wall(&wall, a, b), line(a, b));
        let (across, _) = read(&carrier, &image);
        let sup = across.unwrap();
        assert!(sup <= band().zero(), "{sup:e}");
        let (carrier, image) = off_the_wall(&wall);
        let (off, at) = read(&carrier, &image);
        assert!(
            matches!(off, Err(super::SsiError::CertificateLimb { .. })),
            "{off:?}"
        );
        assert!(!at.spans.is_empty(), "the miss is located: {at:?}");
    }

    /// **Limb 1 names a chart refusal and steers nothing**: off the wall the
    /// refusal is limb 1's by name, a miss past the band and undecided in it,
    /// and the log ends on that station's decision, with no escalation but the
    /// refusal's own. What it leaves refinement is what limb 2 alone leaves.
    /// On the wall, with an image that is off it, no station stands off and
    /// limb 2's own refusal and log stand.
    ///
    /// Red against: a reading of limb 1 that records its limb, its margin or a
    /// station's span; an in-band station named and not logged, or logged
    /// behind limb 2's own escalation.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn limb_one_names_a_chart_refusal_and_steers_nothing() {
        use super::{ImageOnChart, Refused, SectionLimbRead, SsiError, SsiLimb};
        use crate::pcurve_cache::closed_seam_rows::{band, line, off_the_wall, on_wall, tube};
        use geom_core::k_stats::{Bracket, Recorded};
        type Named = (SsiError, SsiError, Recorded);
        let both = |wall: &geom::NurbsSurface<f64>,
                    carrier: &geom::Curve3<f64>,
                    image: &geom::NurbsCurve2<f64>,
                    on: bool|
         -> Named {
            let (mut named, mut alone) = (Refused::default(), Refused::default());
            let bracket = Bracket::open();
            let on_wall = (wall, super::NetClosure::of(wall, band()));
            let limbs = super::chart_limbs(carrier, (0.0, 1.0), image, on_wall, band(), &mut named);
            let log = bracket.finish();
            let read = ImageOnChart::of(carrier, image, on_wall, (0.0, 1.0), band()).unwrap();
            let sup = read.sup(|_| on, band(), &mut alone);
            assert_eq!(format!("{named:?}"), format!("{alone:?}"));
            (limbs.unwrap_err(), sup.unwrap_err(), log)
        };
        let foot = SectionLimbRead::OnLocusFoot.erased();
        let wall = tube();
        let (carrier, image) = off_the_wall(&wall);
        let (limbs, _, log) = both(&wall, &carrier, &image, false);
        assert!(
            matches!(
                limbs,
                SsiError::CertificateLimb {
                    limb: SsiLimb::OnLocus,
                    ..
                }
            ),
            "{limbs:?}"
        );
        assert!(log.escalations.is_empty(), "{log:?}");
        assert_eq!(log.verdicts.last().unwrap().predicate, foot);

        let (a, b) = ((0.2, 0.2), (0.6, 0.8));
        let (limbs, sup, log) = both(&wall, &on_wall(&wall, a, b), &line(a, (0.6, 0.7)), true);
        assert_eq!(format!("{limbs:?}"), format!("{sup:?}"));
        assert!(log.verdicts.iter().all(|v| v.predicate != foot), "{log:?}");

        // A line half the band above a flat wall, its image right under it.
        let (flat, ..) = flat_unit_patch();
        let z = 0.5 * (band().zero() + band().escalate());
        let above = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            [a, b]
                .map(|(x, y)| geom_core::Point3::new(x, y, z))
                .to_vec(),
            vec![1.0; 2],
        )
        .unwrap();
        let above = geom::Curve3::Nurbs(std::sync::Arc::new(above));
        let (limbs, _, log) = both(&flat, &above, &line(a, b), false);
        assert!(
            matches!(
                &limbs,
                SsiError::CertificateEscalated {
                    limb: SsiLimb::OnLocus,
                    cause,
                } if cause.predicate == foot
            ),
            "{limbs:?}"
        );
        let logged: Vec<_> = log.escalations.iter().map(|e| e.predicate()).collect();
        assert_eq!(logged, [foot], "the log's one escalation is the refusal's");
    }

    /// **An escape in the band is located as one past it is**: a dip of
    /// 1e-9 m on the band `(1e-10, 1e-8)` escalates at
    /// `SectionLimbRead::ChartDomain`, and the refusal carries its runs, so
    /// refinement halves there rather than returning the escalation at
    /// the first fit. Both dips are located, and nothing between them.
    ///
    /// Red against: a refusal located only past the band, and a span
    /// across the gap between the dips.
    #[test]
    #[allow(clippy::panic)]
    fn an_escape_in_the_band_is_located_on_both_dips() {
        use super::SsiError;
        let image = polyline_image(&[
            (0.5, 0.5),
            (0.5, -1e-9),
            (0.5, 0.5),
            (0.5, -1e-9),
            (0.5, 0.5),
        ]);
        let (read, at) = hold_to_rectangle(&image, (0.0, 1.0), &flat_unit_patch());
        let Err(SsiError::CertificateEscalated { cause, .. }) = &read else {
            panic!("in the band: {read:?}");
        };
        assert_eq!(
            cause.predicate,
            crate::ssi::certify::SectionLimbRead::ChartDomain.erased()
        );
        assert!(
            matches!(
                at.refusal.map(|r| r.residual),
                Some(crate::ssi::refine::RefusedResidual::InBand)
            ),
            "{at:?}"
        );
        let covers = |t: f64| at.spans.iter().any(|r| r.lo <= t && t <= r.hi);
        assert!(covers(0.25) && covers(0.75), "both dips: {:?}", at.spans);
        assert!(
            !covers(0.5) && at.spans.iter().all(|r| r.hi <= 0.5 || 0.5 <= r.lo),
            "nothing between them: {:?}",
            at.spans
        );
    }

    /// **A carrier that genuinely dips past its wall's rim is refused
    /// through refinement, not certified, and in a few rounds**: the
    /// circle of radius 0.3 on the flat unit patch whose lowest point
    /// lies `d` past `v = 0`, its image the carrier's own, held fixed
    /// while refinement halves the states, as a dip no density of
    /// samples moves. The hold's refusal is located, so refinement
    /// halves once; the refused reach does not fall, so limb 3 is asked,
    /// and where it refuses, refinement returns the hold's own refusal,
    /// its reach the dip (escalated at `SectionLimbRead::ChartDomain` in the band),
    /// not limb 3's.
    ///
    /// Red against: refinement that certifies the dip once the hold's
    /// refusal is located, that halves a reach which does not fall past a
    /// few rounds, or that returns limb 3's refusal for a stalled hold
    /// (`TubeNotOneArc`).
    #[test]
    #[allow(clippy::unwrap_used)]
    fn a_genuine_dip_past_the_rim_is_refused_through_refinement() {
        use super::{Lane, Limbs, SsiError, SsiLimb, certify_located};
        use crate::ssi::ChartedNurbs;
        use crate::ssi::march::MarchContext;
        use crate::ssi::march::tests::{FixedSpeedR3, unit_ctx};
        use geom::{NurbsCurve2, NurbsCurve3, Surface};
        use geom_core::{Band, ErrorTextReading, MarginDiag, Point2, Point3, Vec3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (wall, ..) = flat_unit_patch();
        let rho = 0.3_f64;
        for d in [3e-9, 3e-8, 4e-7] {
            let (cx, cy, h) = (0.5, rho - d, 0.1);
            let (a0, a1) = (-0.39_f64, 0.61_f64);
            let (m, th) = (0.5 * (a0 + a1), 0.5 * (a1 - a0));
            let at = |phi: f64, r: f64| (cx + r * phi.sin(), cy - r * phi.cos());
            let pts = [at(a0, rho), at(m, rho / th.cos()), at(a1, rho)];
            let w = vec![1.0, th.cos(), 1.0];
            let k = || {
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2)
                    .unwrap()
            };
            let carrier = NurbsCurve3::new(
                k(),
                pts.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
                w.clone(),
            )
            .unwrap();
            let pcurve = NurbsCurve2::new(
                k(),
                pts.iter().map(|&(x, y)| Point2::new(x, y)).collect(),
                w,
            )
            .unwrap();
            let sphere = Surface::Sphere {
                frame: geom::Frame::new(Point3::new(cx, cy, h), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(
                    (rho * rho + h * h).sqrt(),
                    geom_core::Tol::witness(),
                ),
            };
            let ctx = MarchContext {
                max_steps: crate::ssi::SSI_MAX_STEPS,
                ..unit_ctx(band)
            };
            let states: Vec<[f64; 3]> = [-0.8, -0.4, 0.0, 0.4, 0.8].map(|x| [x, 0.0, 0.0]).to_vec();
            let mut rounds = 0;
            let got = crate::ssi::refine::refine_by_certificate(
                &FixedSpeedR3::at_speed(1.0),
                crate::ssi::refine::Marched {
                    states,
                    end: crate::ssi::BranchEnd::Cut,
                },
                &ctx,
                band,
                |_, limbs| {
                    rounds += usize::from(limbs == Limbs::All);
                    let lane = Lane::Chart {
                        partner: &sphere,
                        wall: ChartedNurbs::mint(&wall).unwrap(),
                        pcurve: &pcurve,
                    };
                    certify_located(&carrier, lane, 1.0, band, limbs).map(|_| ())
                },
            );
            let held = match &got {
                Err(SsiError::CertificateEscalated { limb, cause }) => {
                    let ends = MarginDiag::diagnostic_f64_for_error_text(cause.margin);
                    *limb == SsiLimb::HullSupChart
                        && cause.predicate
                            == crate::ssi::certify::SectionLimbRead::ChartDomain.erased()
                        && matches!(ends, ErrorTextReading::Enclosure { hi, .. }
                            if hi >= d && hi < 1.01 * d)
                }
                _ => false,
            };
            assert!(
                held,
                "a dip of {d:e} m past the rim is refused by the hold, its reach the dip: {got:?}"
            );
            assert!(
                rounds <= 3,
                "{d:e}: {rounds} rounds for a reach that does not fall"
            );
        }
    }

    /// **Limb 2's bound escalates at `Interval` with its margin as an
    /// enclosure** (4553's second review, MINOR-B): in band, the
    /// escalation names the arm's bound predicate and carries the two ends
    /// of what the bound shows, zero and the bound's own bits, and the error
    /// text renders an enclosure. Red if the margin is flattened to one
    /// `f64` (`Margin::of(hull.sup)`), which reads and renders as a
    /// value. Driven at `hull_limb` itself: on the analytic pair the
    /// SSI door reaches, limb 2 reads under limb 1 under the monotone
    /// step (`review_ssiflat_r2_probes`' probe 5), so no band there
    /// lets limb 2 escalate first.
    #[test]
    #[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    fn the_hull_bound_escalates_with_an_enclosure_at_interval() {
        use super::{ANALYTIC_HULL, CHART_HULL, Hull, SsiError, Subdivided, hull_limb};
        use geom_core::{Band, ErrorTextReading, Interval, MarginDiag};
        let band = Band::new(4.0e-15, 6.0e-15).unwrap();
        let sup = 5.0e-15;
        for arm in [&ANALYTIC_HULL, &CHART_HULL] {
            let hull = Hull {
                sup,
                breaks: vec![0.0, 1.0],
                spans: vec![sup],
                floors: vec![0.0; 2],
                work: 1,
                data: (),
            };
            let mut at = super::Refused::default();
            let err = hull_limb::<Interval>(
                arm,
                Subdivided::Bound(hull, crate::BoundStop::Stall),
                0.0,
                band,
                &mut at,
            )
            .expect_err("a bound in the band escalates");
            let SsiError::CertificateEscalated { ref cause, .. } = err else {
                panic!("{}: not the escalation: {err:?}", arm.sup.erased());
            };
            assert_eq!(cause.predicate, arm.sup.erased());
            let ErrorTextReading::Enclosure { lo, hi } =
                MarginDiag::diagnostic_f64_for_error_text(cause.margin)
            else {
                panic!(
                    "{}: limb 2's margin at Interval must read as an enclosure: {:?}",
                    arm.sup.erased(),
                    cause.margin
                );
            };
            assert_eq!(
                (lo.to_bits(), hi.to_bits()),
                (0.0_f64.to_bits(), sup.to_bits()),
                "{}: the escalation must carry the bound's two ends",
                arm.sup.erased()
            );
            let shown = err.to_string();
            assert!(
                shown.contains("enclosure [") && !shown.contains("NaN"),
                "{}: the text must render the enclosure: {shown}",
                arm.sup.erased()
            );
            assert_eq!(
                at.spans.len(),
                1,
                "{}: the uncleared span is located",
                arm.sup.erased()
            );
        }
    }

    /// **Limb 2's reading of a torus bounds every sampled distance**,
    /// counterexample search: cubic carriers whose controls lie on a
    /// torus (thin to fat, horn and spindle, tilted) displaced by up to a
    /// tenth of the tube, read against the torus by the search's reader
    /// ([`crate::pcurve_cache::limb2_offset_sup`]). A bound holds the
    /// distance `|m − r|` from the torus at points sampled along the
    /// carrier, and a miss's floor is no more than the distance at its
    /// break: a conversion that divided by too much, or floored by too
    /// little, reads red.
    #[test]
    fn a_torus_carriers_limb_two_holds_its_sampled_distance() {
        let mut rng = test_utils::fuzz::start("torus limb 2");
        torus_limb_two_holds(
            &mut rng,
            test_utils::fuzz::scaled(40),
            &test_utils::fuzz::replay(),
        );
    }

    /// [`a_torus_carriers_limb_two_holds_its_sampled_distance`]'s body,
    /// over `cases` draws of `rng`, each failure naming `replay`.
    #[allow(clippy::unwrap_used)]
    fn torus_limb_two_holds(rng: &mut test_utils::fuzz::Rng, cases: usize, replay: &str) {
        use crate::pcurve_cache::projected::Offset;
        use crate::ssi::enclose::tests::{on_torus, torus};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3, Vec3};
        // A reading the reader refuses bounds nothing, so it is passed
        // over; most draws read, or the search searched nothing.
        let mut read_any = 0usize;
        for _ in 0..cases {
            let small = rng.log_uniform(1e-3, 1.0);
            let big = small * rng.range(0.5, 30.0);
            // A torus holds a ring (`geom::RingTorus`): spindle and horn
            // draws are passed over.
            if big <= 1.05 * small {
                continue;
            }
            let c = [
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            ];
            let torus = torus(
                c,
                [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.6],
                big,
                small,
            );
            let (u0, v0) = (rng.range(0.0, 6.3), rng.range(0.0, 6.3));
            let (du, dv) = (rng.range(-0.6, 0.6), rng.range(-2.0, 2.0));
            let lift = small * rng.log_uniform(1e-9, 0.1);
            let points: Vec<Point3<f64>> = (0..6)
                .map(|i| {
                    let s = f64::from(i) / 5.0;
                    let off = Vec3::new(
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                        rng.range(-1.0, 1.0),
                    );
                    on_torus(&torus, u0 + du * s, v0 + dv * s) + off * lift
                })
                .collect();
            let knots = KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap();
            let carrier = NurbsCurve3::new(knots, points, vec![1.0; 6]).unwrap();
            let band = Band::new(1e-12, 1e-11).unwrap();
            let curve = geom::Curve3::Nurbs(std::sync::Arc::new(carrier.clone()));
            let read = crate::pcurve_cache::limb2_offset_sup(
                &curve,
                (0.0, 1.0),
                &torus,
                crate::pcurve_cache::Limb2Locus::Carrier,
                band,
            );
            let ctx = format!("{torus:?}, lift {lift:e}: {replay}");
            // The sample is read in f64 at the point, so it carries the
            // point's own rounding, at the point's scale (its distance
            // from the origin), whatever the torus's size; the bound is
            // of the distance of the f64 data, read exactly.
            let distance = |t: f64| {
                let at = carrier.eval(t);
                let scale = (at - Point3::origin()).norm();
                let Surface::Torus { frame, .. } = torus else {
                    unreachable!()
                };
                let q = at - frame.origin();
                let h = q.dot(frame.axis());
                let rho = (q.norm_squared() - h * h).max(0.0).sqrt();
                let m = (rho - big).hypot(h);
                ((m - small).abs(), scale)
            };
            let slack =
                |x: f64, scale: f64| x * (1.0 + 1e-9) + 1e-15 * big + 8.0 * f64::EPSILON * scale;
            let Ok(read) = read else {
                continue;
            };
            read_any += 1;
            match read.offset {
                Offset::Bound(bound, _) => {
                    for k in 0..=128 {
                        let t = f64::from(k) / 128.0;
                        let (d, scale) = distance(t);
                        assert!(
                            d <= slack(bound, scale),
                            "at {t}: distance {d:e} over the bound {bound:e}; {ctx}"
                        );
                    }
                }
                Offset::Miss { .. } => {
                    let at = read.uncleared[0].lo;
                    let (d, scale) = distance(at);
                    assert!(
                        read.floor() <= slack(d, scale),
                        "break {at}: floor {:e} over the distance {d:e}; {ctx}",
                        read.floor()
                    );
                }
            }
        }
        assert!(
            2 * read_any >= cases,
            "only {read_any} of {cases} draws read: {replay}"
        );
    }

    /// The band the escape rows meter against.
    #[allow(clippy::expect_used)]
    fn band() -> geom_core::Band {
        geom_core::Band::new(1e-10, 1e-8).expect("a band")
    }

    /// A Bézier image over `[0, 1]`, unit weights: `u` and `v` its two
    /// channels' control enclosures.
    #[allow(clippy::expect_used)]
    fn bezier_image(
        u: &[geom_core::Interval],
        v: &[geom_core::Interval],
    ) -> (
        geom_core::spline::KnotVector,
        Vec<geom_core::Interval>,
        Vec<Vec<geom_core::Interval>>,
    ) {
        let degree = u.len() - 1;
        let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        let kv = geom_core::spline::KnotVector::clamped(knots, degree).expect("valid knots");
        let one = geom_core::Interval::from_bounds(1.0, 1.0);
        (kv, vec![one; u.len()], vec![u.to_vec(), v.to_vec()])
    }

    /// An image along the rectangle's bottom edge whose every enclosure
    /// leaves it by a rounding: halving shrinks no such escape, so the
    /// piece is cut once and no more, where every round's halving of
    /// every piece made `2^ESCAPE_ROUNDS` of them for the same bound.
    /// The escape is still reported.
    #[allow(clippy::expect_used)]
    #[test]
    fn an_image_on_the_rectangles_edge_is_not_halved_past_a_round_that_shrank_nothing() {
        let x = |a: f64, b: f64| geom_core::Interval::from_bounds(a, b);
        let edge = x(-1e-16, 1e-16);
        let (kv, w, coords) = bezier_image(&[x(0.1, 0.1), x(0.9, 0.9)], &[edge, edge]);
        let ((over_u, over_v), escaped) = super::image_escape(
            (&kv, &w, &coords),
            (0.0, 1.0),
            [(0.0, 1.0); 2],
            |_| false,
            |(pu, pv)| super::clears(pu + pv, band()),
        )
        .expect("the image's enclosures certify");
        assert_eq!(over_u, 0.0);
        assert!(
            over_v >= 1e-16,
            "the rounding's escape is reported: {over_v}"
        );
        assert!(
            escaped.len() <= 2,
            "a piece whose halving shrank nothing is cut no more: {} pieces",
            escaped.len()
        );
    }

    /// The sag the halving is for: a parabola inside the rectangle whose
    /// control hull leaves it by 0.005 is cut until no piece leaves.
    #[allow(clippy::expect_used)]
    #[test]
    fn a_sag_that_halving_shrinks_is_cut_until_no_piece_escapes() {
        let x = |a: f64| geom_core::Interval::from_bounds(a, a);
        let (kv, w, coords) =
            bezier_image(&[x(0.1), x(0.5), x(0.9)], &[x(0.01), x(-0.005), x(0.01)]);
        let (over, escaped) = super::image_escape(
            (&kv, &w, &coords),
            (0.0, 1.0),
            [(0.0, 1.0); 2],
            |_| false,
            |(pu, pv)| super::clears(pu + pv, band()),
        )
        .expect("the image's enclosures certify");
        assert_eq!(over, (0.0, 0.0), "the parabola's least height is 0.0025");
        assert!(escaped.is_empty());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod node_end_rows {
    use geom::{NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point2, Point3, Tol, Vec3};

    use super::{Lane, Limbs, NODE_BOX_REACH, SsiTube, certify_located};
    use crate::ssi::{ChartedNurbs, SsiError};

    /// The saddle `S(u, v) = (u, v, s·(u − ½)(v − ½))`: against `z = 0`
    /// it crosses at the node `(½, ½)` along `u = ½` and `v = ½`, and its
    /// Hessian's least singular value there is `s`.
    fn saddle(s: f64) -> NurbsSurface<f64> {
        let k1 = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let z = 0.25 * s;
        NurbsSurface::new(
            k1.clone(),
            k1,
            vec![
                Point3::new(0.0, 0.0, z),
                Point3::new(0.0, 1.0, -z),
                Point3::new(1.0, 0.0, -z),
                Point3::new(1.0, 1.0, z),
            ],
            vec![1.0; 4],
        )
        .unwrap()
    }

    fn level() -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's tolerance forms a band")
    }

    /// The degree-1 chain through the chart points `pts` (its carrier
    /// their images on the plane), on their chord-length parameters, at
    /// the certificate door, on the unit saddle.
    fn certified(pts: &[(f64, f64)]) -> Result<SsiTube, SsiError> {
        certified_on(1.0, pts)
    }

    /// [`certified`] on the saddle of least singular value `s`.
    fn certified_on(s: f64, pts: &[(f64, f64)]) -> Result<SsiTube, SsiError> {
        let mut t = vec![0.0];
        for w in pts.windows(2) {
            let last = *t.last().unwrap();
            t.push(last + (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1));
        }
        let total = *t.last().unwrap();
        let mut knots = vec![0.0];
        knots.extend(t.iter().map(|x| x / total));
        knots.push(1.0);
        let kv = KnotVector::clamped(knots, 1).unwrap();
        let pcurve = NurbsCurve2::new(
            kv.clone(),
            pts.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
            vec![1.0; pts.len()],
        )
        .unwrap();
        let carrier = NurbsCurve3::new(
            kv,
            pts.iter().map(|&(u, v)| Point3::new(u, v, 0.0)).collect(),
            vec![1.0; pts.len()],
        )
        .unwrap();
        let (wall, plane) = (saddle(s), level());
        let lane = Lane::Chart {
            partner: &plane,
            wall: ChartedNurbs::mint(&wall).unwrap(),
            pcurve: &pcurve,
        };
        certify_located(&carrier, lane, 1.0, band(), Limbs::All)
            .map(|c| c.tube)
            .map_err(|e| e.error)
    }

    /// Chart points along `v = ½` from the rim halving toward `u = ½`,
    /// `steps` of them, the last `0.5·2^−steps` short of the node.
    fn halving(steps: i32) -> Vec<(f64, f64)> {
        (0..=steps)
            .map(|k| (0.5 - 0.5 * 0.5f64.powi(k), 0.5))
            .collect()
    }

    /// **A chain is read as ending at a node only where its end is at
    /// the node** (C2's node end): the node's own reading places the node
    /// within ε of the end, and its box is twice the end span's
    /// reach, or twice `NODE_BOX_REACH` of the node's settle reaches where
    /// the span reaches farther. A chain along `v = ½` halving toward the node
    /// and ending on it certifies, its end the node's. The same chain
    /// carried on past the node by twenty band escalations or a
    /// centimetre, or turning onto `u = ½` within its last span,
    /// escalates: limb 3's transverse enclosure straddles at the node,
    /// which no node box waives. Ending short of it by 1.56 cm, it is an arc's end and
    /// no node's. One span onto the node ends at it from inside that cap,
    /// its box the span's, and from just past it and from ten times as
    /// far, its box the cap's and no wider, on the saddles of least
    /// singular value 1 and 4, at every band.
    ///
    /// An end within ε of the node along the edge is at it, and one past
    /// it or short of it by more is not.
    ///
    /// Red against: the node box read over the end span's reach with no
    /// bound by the node, the end left unbound to the node, and the end
    /// bound to it by the box the node is looked for in.
    #[test]
    fn a_chain_ends_at_a_node_only_where_its_end_is_at_the_node() {
        let mut at = halving(14);
        at.push((0.5, 0.5));
        let tube = certified(&at).expect("a chain halving onto the node certifies");
        let SsiTube::Chart { nodes, .. } = tube else {
            panic!("a chart tube: {tube:?}");
        };
        assert!(
            nodes[0].is_none() && nodes[1].is_some(),
            "its end is the node's: {nodes:?}"
        );
        let past = |by: f64| {
            let mut p = halving(14);
            p.push((0.5 + by, 0.5));
            p
        };
        let mut turn = halving(14);
        turn.extend([(0.5, 0.5), (0.5, 0.5 + 5e-5)]);
        let refusals = [
            (
                "past by twenty band escalations",
                past(20.0 * band().escalate()),
            ),
            ("past by a centimetre", past(1e-2)),
            ("turning onto the other line", turn),
        ];
        let short = certified(&halving(5));
        assert!(
            matches!(
                short,
                Ok(SsiTube::Chart {
                    nodes: [None, None],
                    ..
                })
            ),
            "short by 1.56 cm: an arc's end, not a node's: {short:?}"
        );
        for (what, pts) in refusals {
            let got = certified(&pts);
            assert!(
                got.as_ref().is_err_and(SsiError::tube_enclosure_undecided),
                "{what}: escalates at the node, not {got:?}"
            );
        }
        // Within ε of the node along the edge, either side of it, the end is
        // at it; farther, the node is inside the edge or the edge stops
        // short of it, where the angle is in band.
        let eps = band().zero();
        let to = |off: f64| {
            let mut p = halving(14);
            p.push((0.5 + off, 0.5));
            certified(&p)
        };
        for off in [0.9, -0.9] {
            let got = to(off * eps);
            assert!(
                matches!(
                    got,
                    Ok(SsiTube::Chart {
                        nodes: [None, Some(_)],
                        ..
                    })
                ),
                "{off} ε past the node: {got:?}"
            );
        }
        for off in [1.1, -1.1, 1.5, 10.0, 35.0] {
            let got = to(off * eps);
            assert!(got.is_err(), "{off} ε past the node: {got:?}");
        }
        // The farthest an end span may reach from the node, in chart
        // units: `NODE_BOX_REACH` settle reaches `√(NODE_SETTLE_FLOOR·ε′/σ)`,
        // the chart speeds cancelling (equal along `u` and `v`, and
        // `|∇φ| = 1` against `z = 0`).
        for sigma in [1.0, 4.0] {
            let cap = NODE_BOX_REACH
                * (crate::ssi::ends::NODE_SETTLE_FLOOR * band().escalate() / sigma).sqrt();
            let onto =
                |reach: f64| certified_on(sigma, &[(0.0, 0.5), (0.5 - reach, 0.5), (0.5, 0.5)]);
            let inside = onto(0.99 * cap);
            assert!(
                matches!(
                    inside,
                    Ok(SsiTube::Chart {
                        nodes: [None, Some(_)],
                        ..
                    })
                ),
                "σ {sigma}: one span reaching 0.99 of the cap {cap:e} ends at the node: {inside:?}"
            );
            for past in [1.01, 10.0] {
                let got = onto((past * cap).min(0.49));
                let Ok(SsiTube::Chart {
                    nodes: [None, Some(half)],
                    ..
                }) = got
                else {
                    panic!("σ {sigma}: one span reaching {past} of the cap {cap:e}: {got:?}");
                };
                let most = NODE_BOX_REACH * cap * (1.0 + 1e-9);
                assert!(
                    half.0 <= most && half.1 <= most,
                    "σ {sigma}: one span reaching {past} of the cap {cap:e} has the box {half:?}"
                );
            }
        }
    }
}

/// The search's limb 2 on the edge certificate's reader: what reading
/// the surface's carrier rather than a face changes, and what the
/// reader's enclosure-valued coefficients admit.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod one_reader_rows {
    use std::sync::Arc;

    use geom::{Curve3, Frame, NurbsCurve3, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point3, Vec3};

    use crate::pcurve_cache::projected::Offset;
    use crate::pcurve_cache::{Limb2Locus, limb2_offset_sup};

    /// The segment from `a` to `b` as a degree-1 spline on `[0, 1]`.
    fn segment(a: Point3<f64>, b: Point3<f64>) -> Curve3<f64> {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots, vec![a, b], vec![1.0; 2]).unwrap(),
        ))
    }

    /// **A search reads a cone as the double cone**: a ruling through
    /// the apex runs from `z = −1` on the mirror nappe to `z = 1` on the
    /// opening one. Read against the carrier it lies on the cone, the
    /// part at the apex read by `√|f|`; read against a face, its middle
    /// sits at the apex and names no nappe, so the reading refuses.
    ///
    /// Red against: a carrier reading that asks the face's nappe.
    #[test]
    fn a_search_reads_a_cone_as_the_double_cone() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let half_angle: f64 = 0.5;
        let cone = Surface::Cone(geom::Cone::at_apex(
            Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ));
        let on = |z: f64| Point3::new(z * half_angle.tan(), 0.0, z);
        let ruling = segment(on(-1.0), on(1.0));
        let carrier =
            limb2_offset_sup(&ruling, (0.0, 1.0), &cone, Limb2Locus::Carrier, band).unwrap();
        let Offset::Bound(bound, _) = carrier.offset else {
            panic!("the double cone holds the ruling: {carrier:?}");
        };
        assert!(bound <= band.zero(), "the ruling's bound {bound:e} clears");
        let face = limb2_offset_sup(&ruling, (0.0, 1.0), &cone, Limb2Locus::Face, band);
        assert!(
            face.is_err(),
            "a face's nappe is not named at the apex: {face:?}"
        );
    }

    /// **The double cone's lever is `|z|`'s**: a segment `δ = 10⁻⁷` m off
    /// the mirror nappe, far from the apex, read against the carrier. The
    /// lever `ρ cos α + |z| sin α` is large there and the bound is the
    /// offset itself; the opening nappe's `ρ cos α + z sin α` vanishes on
    /// the mirror generator, and its fallback `√|f|` reads about 3·10⁻⁴.
    ///
    /// Red against: the double cone read with a nappe's `σz`.
    #[test]
    fn the_double_cones_lever_reads_the_mirror_nappe() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let half_angle: f64 = 0.5;
        let cone = Surface::Cone(geom::Cone::at_apex(
            Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(half_angle),
        ));
        let delta = 1e-7;
        let off = |z: f64| Point3::new(z * half_angle.tan() - delta, 0.0, z);
        let segment = segment(off(-1.5), off(-0.5));
        let read =
            limb2_offset_sup(&segment, (0.0, 1.0), &cone, Limb2Locus::Carrier, band).unwrap();
        let Offset::Bound(bound, _) = read.offset else {
            panic!("the double cone bounds the segment: {read:?}");
        };
        let distance = delta * half_angle.cos();
        assert!(
            (0.5 * distance..=4.0 * distance).contains(&bound),
            "the bound {bound:e} is the offset {distance:e}"
        );
    }

    /// **A widened plane certifies as the family it is**: at `Interval`
    /// a plane whose normal encloses a turn of 10⁻¹² rad (far wider than
    /// a frame's rounding) and a segment on its nominal plane. The
    /// search's analytic limbs pass, their bound covering what the turn
    /// moves the segment's far end by and no more than ten times it; a
    /// segment lifted a micron off refuses on its measured miss.
    ///
    /// Red against: an operand read at a midpoint or refused as widened.
    #[test]
    fn a_widened_plane_certifies_as_the_family_it_is() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let p = |x: f64| Interval::from_bounds(x, x);
        let turn = 1e-12;
        let plane = Surface::Plane {
            frame: Frame::new(
                Point3::new(p(0.0), p(0.0), p(0.0)),
                Vec3::new(Interval::from_bounds(-turn, turn), p(0.0), p(1.0)),
                Vec3::new(p(1.0), p(0.0), p(0.0)),
            ),
        };
        let at = |z: f64| {
            segment(Point3::new(0.0, 0.0, z), Point3::new(2.0, 0.0, z)).fixture_at(
                geom_core::lift::Stated(<Interval as geom_core::Real>::from_f64),
            )
        };
        let mut refused = super::Refused::default();
        let (_, sup) =
            super::analytic_limbs(&at(0.0), (p(0.0), p(1.0)), &plane, band, &mut refused)
                .unwrap_or_else(|e| panic!("the family holds the segment: {e:?}"));
        let sup = geom_core::test_support::RawEnds::hi(sup);
        assert!(
            (2.0 * turn..=20.0 * turn).contains(&sup),
            "the bound {sup:e} reads the family's spread at the far end"
        );
        let mut refused = super::Refused::default();
        let off = super::analytic_limbs(&at(1e-6), (p(0.0), p(1.0)), &plane, band, &mut refused);
        assert!(off.is_err(), "a micron off refuses: {off:?}");
        assert!(!refused.spans.is_empty(), "the refusal is located");
    }
}

/// PR 8922 review rows: the order [`Clearance::least`] folds a chain's
/// straddles in reaches the decision, not only the report.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod least_order_rows {
    use super::{Clearance, tube_transversality};
    use crate::ssi::SsiError;
    use geom_core::{Band, Interval};

    fn straddle(lo: f64, hi: f64) -> Clearance {
        Clearance::Straddles(Interval::from_bounds(lo, hi))
    }

    /// **A chain with one box whose straddle lies inside the zero band
    /// refuses as a sliver, whichever box comes first.** The fold keeps
    /// the straddle nearer zero at its far end, so the in-band box
    /// decides `Zero` over a box whose straddle reaches past the band.
    /// Red if the fold keeps the wider straddle, which escalates and
    /// hides the decided sliver.
    #[test]
    fn an_in_band_straddle_decides_the_chain_over_a_wider_one() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (wide, sliver) = (straddle(-0.5, 0.5), straddle(-1e-10, 2e-10));
        for chain in [wide.least(sliver), sliver.least(wide)] {
            let got = tube_transversality(chain, 1.0, (4, None), band);
            assert!(
                matches!(got, Err(SsiError::TubeStraddles { .. })),
                "{chain:?}: the in-band straddle decides the chain, got {got:?}"
            );
        }
    }

    /// **A straddle past the band speaks over any clearance**, an in-band
    /// one included: the chain escalates on the straddle, never proves.
    #[test]
    fn a_straddle_speaks_over_every_clearance() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        for clear in [0.5, 5e-9, 5e-10] {
            let chain =
                Clearance::Clear(Interval::from_bounds(clear, 0.5)).least(straddle(-0.5, 0.5));
            assert!(chain.clear().is_none(), "{clear:e}: {chain:?} proves");
            let got = tube_transversality(chain, 1.0, (4, None), band);
            assert!(
                got.as_ref().is_err_and(SsiError::tube_enclosure_undecided),
                "{clear:e}: {got:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod limb_one_rows {
    use geom::{Curve3, Surface};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Decide, Interval, Point3, Real, Tol, Vec3};

    use super::{
        CHART_HULL, Hull, Refused, RefusedResidual, SectionLimbRead, SsiError, SsiLimb, Subdivided,
        analytic_limbs, hull_limb,
    };
    use crate::pcurve_cache::Limb2Locus;
    use crate::within_band::BandReading;

    const TAU: f64 = core::f64::consts::TAU;

    fn frame<T: Real>() -> geom::Frame<T> {
        geom::Frame::new(
            Point3::new(T::zero(), T::zero(), T::zero()),
            Vec3::new(T::zero(), T::zero(), T::one()),
            Vec3::new(T::one(), T::zero(), T::zero()),
        )
    }

    /// A sphere of radius `big` about the origin, and its equator pushed
    /// out to radius `big + d`: every point of the circle `d` from it.
    fn pushed_equator<T: Decide>(big: f64, d: f64) -> (Surface<T>, Curve3<T>) {
        let sphere = Surface::Sphere {
            frame: frame(),
            radius: geom::Radius::fixture(T::from_f64(big), Tol::witness()),
        };
        let circle = Curve3::circle(
            Point3::new(T::zero(), T::zero(), T::zero()),
            Vec3::new(T::zero(), T::zero(), T::one()),
            geom_core::Size::fixture(T::from_f64(big + d)),
            Vec3::new(T::one(), T::zero(), T::zero()),
        );
        (sphere, circle)
    }

    /// The row at the scalar `$T`: the near circle passes limbs 1 and 2,
    /// limb 1's worst the distance's floor; the far one refuses at limb 1
    /// on its floor. A macro, so the row is spelled once at two concrete
    /// scalars and names no bound.
    macro_rules! near_passes_far_refuses {
        ($T:ty, $lane:expr) => {{
            type T = $T;
            let lane: &str = $lane;
            let (eps, big) = (1e-6, 1e-4);
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let params = (T::zero(), T::from_f64(TAU));
            let (sphere, near) = pushed_equator::<T>(big, 0.998 * eps);
            let (worst, sup) =
                analytic_limbs(&near, params, &sphere, band, &mut Refused::default())
                    .unwrap_or_else(|e| {
                        panic!(
                            "{lane}: the search's limbs 1 and 2 pass where the reader does: {e:?}"
                        )
                    });
            let (worst, sup) = (worst.hi(), sup.hi());
            assert!(
                worst <= 0.998 * eps && worst > 0.99 * eps && sup <= eps,
                "{lane}: limb 1's worst {worst:e} is the distance's floor; limb 2's bound {sup:e} \
             clears"
            );
            let (sphere, far) = pushed_equator::<T>(big, 20.0 * eps);
            let mut at = Refused::default();
            let refused = analytic_limbs(&far, params, &sphere, band, &mut at);
            assert!(
                matches!(
                    refused,
                    Err(SsiError::CertificateLimb {
                        limb: SsiLimb::OnLocus,
                        ..
                    })
                ),
                "{lane}: a circle 20ε out is a miss at limb 1: {refused:?}"
            );
            let floor = match at.refusal.map(|r| r.residual) {
                Some(RefusedResidual::Floor(floor)) => floor,
                other => panic!("{lane}: limb 1 refuses on a floor: {other:?}"),
            };
            assert!(
                floor <= 20.0 * eps && floor > 19.9 * eps,
                "{lane}: the refused floor {floor:e} is the distance 2e-5 from below"
            );
        }};
    }

    /// **The search's limb 1 reads the reader's measured miss**: a circle
    /// `0.998ε` outside a sphere of radius `100ε` is within the band, and
    /// its linearized residual `d·(1 + d/2R)` reads `1.003ε`, past it. The
    /// reader reads it within, and so do the search's limbs 1 and 2, at
    /// `f64` and at `Interval`, limb 1's worst the distance rather than
    /// the residual; a circle `20ε` out is refused at limb 1 on its floor.
    #[test]
    fn the_searchs_limb_one_reads_the_distance_not_the_linearized_residual() {
        let eps = 1e-6;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let (sphere, near) = pushed_equator::<f64>(1e-4, 0.998 * eps);
        let residual = crate::implicit::implicit_residual(&sphere, near.eval(0.3));
        assert!(
            residual > eps,
            "FIXTURE: the linearized residual {residual:e} reads past the band {eps:e}"
        );
        let reader =
            crate::within_band::read(&near, (0.0, TAU), &sphere, Limb2Locus::Carrier, band);
        assert!(
            matches!(reader, Ok(BandReading::Within { .. })),
            "the reader reads the circle within the band: {reader:?}"
        );
        near_passes_far_refuses!(f64, "f64");
        near_passes_far_refuses!(Interval, "Interval");
    }

    /// What a floor in the band's gap must refuse as, `at` metres off: the
    /// escalation of `limb`'s own reading, recorded once and kept for the
    /// refinement as one in band.
    fn assert_refuses_in_gap<R: core::fmt::Debug>(
        what: &str,
        (limb, predicate): (SsiLimb, SectionLimbRead),
        (got, at, off): (Result<R, SsiError>, &Refused, f64),
        recorded: &geom_core::k_stats::Recorded,
    ) {
        let Err(SsiError::CertificateEscalated { limb: said, cause }) = got else {
            panic!("{what}: not the floor's escalation: {got:?}");
        };
        assert_eq!(
            (said, cause.predicate),
            (limb, predicate.erased()),
            "{what}"
        );
        assert!(cause.in_band() && !cause.may_be_zero(), "{what}: {cause:?}");
        // Limb 1 holds its floor at the enclosure scalar, whatever the caller's.
        assert_eq!(cause.terminal_sliver, limb == SsiLimb::OnLocus, "{what}");
        let (lo, hi) = match cause.margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(at) => (at, at),
            geom_core::ErrorTextReading::Enclosure { lo, hi } => (lo, hi),
            geom_core::ErrorTextReading::Invalid => (f64::NAN, f64::NAN),
        };
        assert!(
            lo > 0.99 * off && hi <= 1.000_001 * off,
            "{what}: [{lo:e}, {hi:e}] reads {off:e}"
        );
        assert!(
            at.refusal
                .is_some_and(|r| r.limb == limb && matches!(r.residual, RefusedResidual::InBand)),
            "{what}: {:?}",
            at.refusal
        );
        assert!(!at.spans.is_empty(), "{what}: located");
        let open: Vec<_> = (recorded.escalations.iter().map(|e| e.predicate())).collect();
        assert_eq!(open, [predicate.erased()], "{what}: recorded once");
    }

    /// **A floor past ε that shows no miss refuses on itself, at each of the
    /// search's three floors**: a station of limb 1, a break of limb 2 against
    /// an analytic operand, and a break of a chart's hull. The distance is past
    /// ε there, so no nearer bound could clear it, and the refusal is the
    /// measured value's. Red where such a floor is read as no miss alone, which
    /// refuses on the bound over it.
    #[test]
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, assertion: the row reads the log a reading leaves, held as a value"
    )]
    fn a_floor_in_the_gap_refuses_on_itself_at_each_floor() {
        // A macro, so the row is spelled once at two scalars and names no bound.
        macro_rules! rows {
            ($T:ty) => {{
                type T = $T;
                let eps = 1e-6;
                let band = Band::new(eps, 10.0 * eps).unwrap();
                let off = 5.0 * eps;

                let (sphere, circle) = pushed_equator::<T>(1.0, off);
                let mut at = Refused::default();
                let whole = (T::zero(), T::from_f64(TAU));
                let (got, log) = geom_core::k_stats::detached(|| {
                    analytic_limbs(&circle, whole, &sphere, band, &mut at)
                });
                assert_refuses_in_gap(
                    "limb 1",
                    (SsiLimb::OnLocus, SectionLimbRead::OnLocus),
                    (got, &at, off),
                    log.recorded(),
                );

                // On the plane at each of limb 1's stations, off it at one break
                // between two of them.
                let knots = vec![0.0, 0.0, 0.25, 0.3125, 0.375, 1.0, 1.0];
                let bent = geom::NurbsCurve3::new(
                    geom_core::spline::KnotVector::clamped(knots, 1).unwrap(),
                    [
                        (0.0, 0.0),
                        (0.25, 0.0),
                        (0.3125, off),
                        (0.375, 0.0),
                        (1.0, 0.0),
                    ]
                    .map(|(x, z)| Point3::new(x, 0.0, z))
                    .to_vec(),
                    vec![1.0; 5],
                )
                .unwrap();
                let bent = Curve3::Nurbs(std::sync::Arc::new(bent))
                    .fixture_at(geom_core::lift::Stated(T::from_f64));
                let plane = Surface::Plane {
                    frame: frame::<T>(),
                };
                let mut at = Refused::default();
                let (got, log) = geom_core::k_stats::detached(|| {
                    analytic_limbs(&bent, (T::zero(), T::one()), &plane, band, &mut at)
                });
                assert_refuses_in_gap(
                    "limb 2",
                    (SsiLimb::HullValue, SectionLimbRead::HullValue),
                    (got, &at, off),
                    log.recorded(),
                );

                let hull = Hull {
                    sup: 2.0 * off,
                    breaks: vec![0.0, 0.5, 1.0],
                    spans: vec![2.0 * off; 2],
                    floors: vec![0.0, off, 0.0],
                    work: 2,
                    data: (),
                };
                let stopped = Subdivided::Value {
                    hull,
                    at: 0.5,
                    floor: off,
                };
                let mut at = Refused::default();
                let (got, log) = geom_core::k_stats::detached(|| {
                    hull_limb::<T>(&CHART_HULL, stopped, 0.0, band, &mut at)
                });
                assert_refuses_in_gap(
                    "a chart's break",
                    (SsiLimb::HullValueChart, SectionLimbRead::HullValueChart),
                    (got, &at, off),
                    log.recorded(),
                );
            }};
        }
        rows!(f64);
        rows!(Interval);
    }

    /// **Limb 1 refuses by name an operand its meter does not read**: a
    /// spindle sheet has no composite chart, so the search's limb 1 is
    /// not run silently past; it refuses as an unsupported certificate.
    #[test]
    fn limb_one_refuses_an_operand_it_cannot_meter_by_name() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let spindle = Surface::Spindle {
            frame: frame::<f64>(),
            sheet: geom::SpindleSheet::fixture(1.0, 2.0, Tol::witness()),
        };
        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(3.0),
            Vec3::unit_x(),
        );
        let refused = analytic_limbs(&circle, (0.0, TAU), &spindle, band, &mut Refused::default());
        assert!(
            matches!(
                refused,
                Err(SsiError::UnsupportedCertificate { what }) if what.starts_with("limb 1")
            ),
            "limb 1 names the operand it cannot meter: {refused:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod node_cube_rows {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Vec3};

    use super::{Box3, Link, NodeCubes};

    fn bx(x: (f64, f64), y: (f64, f64)) -> Box3 {
        Box3 {
            x: Interval::from_bounds(x.0, x.1),
            y: Interval::from_bounds(y.0, y.1),
            z: Interval::from_bounds(0.0, 0.0),
        }
    }

    /// **A node's cube absorbs the links beside it only where it holds
    /// their padded boxes** (`NodeCubes::close`): of three ordinary links
    /// after the start's cube of half-width 1 about the origin, the one
    /// whose padded box it holds goes, its span the cube's; the one whose
    /// raw box it holds but whose padded box reaches past its face stays,
    /// padded; and so does the one outside. The cube's own box is the
    /// node's, whole. Red under absorption read off the raw box (the
    /// second link would go, the carrier's tube about it unread), or off
    /// a link past the first that the cube does not hold.
    #[test]
    fn a_nodes_cube_absorbs_only_the_links_whose_padded_box_it_holds() {
        let link = |raw: Box3, span: (f64, f64)| Link::<f64> {
            raw,
            e: Vec3::new(1.0, 1.0, 0.0),
            span,
            base: 0,
        };
        let origin = bx((0.0, 0.0), (0.0, 0.0));
        let cubes = NodeCubes {
            at: [Some((origin, 1.0)), None],
        };
        let first = [
            link(bx((0.0, 0.3), (0.0, 0.3)), (0.0, 0.1)),
            link(bx((0.3, 0.4), (0.3, 0.4)), (0.1, 0.2)),
            link(bx((0.95, 0.99), (0.95, 0.99)), (0.2, 0.3)),
            link(bx((1.2, 1.3), (1.2, 1.3)), (0.3, 0.4)),
        ];
        let cube = cubes.cube(0).unwrap();
        let padded = |l: &Link<f64>| l.raw.pad(cubes.pad(l.raw, 10.0));
        assert!(
            padded(&first[1]).contained_in(cube)
                && first[2].raw.contained_in(cube)
                && !padded(&first[2]).contained_in(cube),
            "FIXTURE: the second link's padded box in the cube, the third's raw box only"
        );
        let ordinary = first[1..].iter().map(|l| (*l, None)).collect();
        let cover = cubes.close(&first, ordinary, None, 10.0);
        let spans: Vec<(f64, f64)> = cover.links.iter().map(|l| l.span).collect();
        assert_eq!(spans, [(0.0, 0.2), (0.2, 0.3), (0.3, 0.4)]);
        assert_eq!(cover.padded.len(), cover.links.len());
        let same = |a: Box3, b: Box3| {
            [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
                .iter()
                .all(|(i, j)| i.lo() == j.lo() && i.hi() == j.hi())
        };
        assert!(same(cover.links[0].raw, cube) && same(cover.padded[0], cube));
        assert!(same(cover.padded[1], padded(&first[2])));
    }

    /// **A chain's end at a cone's apex is the node's only where the
    /// partner holds the apex** (`cube_ends`, `SectionLimbRead::ApexOnPartner`): a
    /// carrier into the apex of the 45° cone about `z` along its ruling
    /// `x = 0, y = z`, its last span inside the widest cube, ends at the
    /// node against the plane `x = 0`, which cuts the cone in two rulings
    /// through the apex, and as an arc's against the plane `x = 10⁻⁴`,
    /// which misses the apex by twenty widths of the band; against the
    /// plane `z = 0`, which holds the apex but meets the cone there
    /// alone, a touch and no node, the end claims no cube down to its
    /// link's and is unclaimed, naming the widest cube
    /// ([`super::OneArcRefusal::NodeUnclaimed`]'s reading). Red where the
    /// partner's value at the apex goes unread: that plane's gradient
    /// claims the cube as the other's does; and red where an unclaimed
    /// cube is read as the node's.
    #[test]
    fn an_end_at_the_apex_is_the_nodes_only_where_the_partner_holds_it() {
        use super::{CoverBase, CubeEnd, cube_ends};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        let plane = |x: f64| Surface::Plane {
            frame: geom::Frame::new(Point3::new(x, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
        };
        let carrier = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.999, 1.0, 1.0], 1).unwrap(),
            vec![
                Point3::new(0.0, 0.1, 0.1),
                Point3::new(0.0, 1e-4, 1e-4),
                Point3::origin(),
            ],
            vec![1.0; 3],
        )
        .unwrap();
        let base = CoverBase::of(&carrier);
        let widest = crate::ssi::march::node_cube_half(band.escalate(), 1.0);
        assert!(
            2e-4 < widest,
            "FIXTURE: the last span lies in the widest cube, {widest:e} across half"
        );
        let through = cube_ends(&base, (&cone, &plane(0.0)), (band, 1.0));
        assert!(
            matches!(through, [CubeEnd::Arc, CubeEnd::Node(_)]),
            "against a plane through the apex: {through:?}"
        );
        let off = cube_ends(&base, (&cone, &plane(1e-4)), (band, 1.0));
        assert_eq!(off, [CubeEnd::Arc; 2], "against a plane off the apex");
        assert_eq!(
            cube_ends(&base, (&plane(1e-4), &cone), (band, 1.0)),
            [CubeEnd::Arc; 2],
            "the same, either way round"
        );
        let touch = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        assert_eq!(
            cube_ends(&base, (&cone, &touch), (band, 1.0)),
            [
                CubeEnd::Arc,
                CubeEnd::Unclaimed(super::CubeNode::Apex, widest)
            ],
            "against a plane touching the cone at its apex alone"
        );
    }

    /// **A chain's end at a crossing tangency is the node's only where
    /// the cube's one tangency is proved a node there** (`cube_ends`,
    /// `ssi::crossing`): a carrier along the section of the 45° cone about
    /// `z` and the rod along `x` about `(0, 0, 1)` of radius `1/√2` into
    /// its crossing at `(0, ½, ½)`, its last span inside the widest cube,
    /// ends at the node in either order; against the rod `10⁻⁴` wider,
    /// whose critical point stands off the cone by a hundred thousand
    /// widths of the band, it ends as an arc's; and a carrier into the
    /// touch of a rod of radius `0.3` resting on the cone at `(0, 1, 1)`
    /// ends as an arc's, a touch being no node. Against the rod `3·10⁻⁹`
    /// wider, whose crossing's partner value stands in the band, the end
    /// is the crossing's and unclaimed, naming it. Over a domain `10⁶`
    /// across, whose widest cube holds the other crossing, the cone's
    /// apex and the rod's axis, the cube claimed is a narrower one. Red
    /// under the crossing's claim skipped (every end an arc's, the
    /// march's crossings left unclaimed), under the partner's value unread
    /// (the wider rod's node), under the kinds read the other way (the
    /// touch's node, the crossing's arc), under an undecided seed reading
    /// read as an arc's end, under the cube claimed without reading it
    /// (the widest claimed), and under the cube never halved (unclaimed).
    #[test]
    fn an_end_at_a_crossing_is_the_nodes_only_where_the_tangency_is_a_node() {
        use super::{CoverBase, CubeEnd, cube_ends};
        use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
        ));
        let rod = |origin: Point3<f64>, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(origin, Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        // The section's branch `z = ½ + x/√2`, `y = √(z² − x²)`, at `x`.
        let on_section = |x: f64| {
            let z = 0.5 + x * FRAC_1_SQRT_2;
            Point3::new(x, (z * z - x * x).sqrt(), z)
        };
        let into = |points: [Point3<f64>; 3]| {
            NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.999, 1.0, 1.0], 1).unwrap(),
                points.to_vec(),
                vec![1.0; 3],
            )
            .unwrap()
        };
        let carrier = into([on_section(0.1), on_section(1e-4), on_section(0.0)]);
        let base = CoverBase::of(&carrier);
        let widest = crate::ssi::march::node_cube_half(band.escalate(), 1.0);
        assert!(
            2e-4 < widest,
            "FIXTURE: the last span lies in the widest cube, {widest:e} across half"
        );
        let graze = rod(Point3::new(0.0, 0.0, 1.0), FRAC_1_SQRT_2);
        for (what, pair) in [
            ("cone first", (&cone, &graze)),
            ("rod first", (&graze, &cone)),
        ] {
            let read = cube_ends(&base, pair, (band, 1.0));
            assert!(
                matches!(read, [CubeEnd::Arc, CubeEnd::Node(h)] if h > 0.0 && h <= widest),
                "into the crossing, {what}: {read:?}"
            );
        }
        let wider = rod(Point3::new(0.0, 0.0, 1.0), FRAC_1_SQRT_2 + 1e-4);
        assert_eq!(
            cube_ends(&base, (&cone, &wider), (band, 1.0)),
            [CubeEnd::Arc; 2],
            "against a rod whose tangency misses the cone"
        );
        let at = Point3::new(0.0, 1.0, 1.0);
        let normal = Vec3::new(0.0, 1.0, -1.0).normalize();
        let touching = rod(at + normal * 0.3, 0.3);
        // The rod `3·10⁻⁹` wider: its crossing stands off the cone within
        // the band's escalation, so the cube about the end reads its
        // partner value undecided, and the end is the crossing's,
        // unclaimed.
        let near = rod(Point3::new(0.0, 0.0, 1.0), FRAC_1_SQRT_2 + 3e-9);
        assert_eq!(
            cube_ends(&base, (&cone, &near), (band, 1.0)),
            [
                CubeEnd::Arc,
                CubeEnd::Unclaimed(super::CubeNode::CrossingUnread, widest)
            ],
            "against a rod whose crossing stands in the band off the cone"
        );
        // Over a domain `10⁶` across the widest cube reaches `1.6` about
        // the node, holding the cone's apex, the rod's axis and the
        // other crossing at `(0, −½, ½)`: the cube claimed is one that
        // holds none of them.
        let far = crate::ssi::march::node_cube_half(band.escalate(), 1e6);
        let read = cube_ends(&base, (&cone, &graze), (band, 1e6));
        assert!(
            matches!(read, [CubeEnd::Arc, CubeEnd::Node(h)] if h < 0.5 && h < far),
            "into the crossing over a wide domain, the widest {far:e}: {read:?}"
        );
        let carrier = into([at + Vec3::unit_x() * 0.1, at + Vec3::unit_x() * 1e-4, at]);
        let base = CoverBase::of(&carrier);
        assert_eq!(
            cube_ends(&base, (&cone, &touching), (band, 1.0)),
            [CubeEnd::Arc; 2],
            "into a touch"
        );
    }

    /// **A chain's end is at a node within ε of it, and past that is an
    /// arc's, naming no node** (`cube_ends`, `stands_within`): into the
    /// apex of the 45° cone about `z` on a cylinder along `z` through it, a
    /// pair whose crossing is read too, and into that cone's crossing with
    /// the rod along `x`, the end `off` ε short of the node along the
    /// section. Red where an apex past ε is
    /// handed to the crossing's reading, which isolates no tangency in the
    /// cube that holds it and has the end unclaimed at a crossing that is
    /// not there.
    #[test]
    fn an_end_past_eps_of_a_node_is_an_arcs() {
        use super::{CoverBase, CubeEnd, cube_ends};
        use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};
        use geom::{NurbsCurve3, Surface};
        use geom_core::spline::KnotVector;
        use geom_core::{Band, Point3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
        ));
        let round = |origin: Point3<f64>, axis: Vec3<f64>, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, Vec3::unit_y()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let post = round(Point3::new(0.5, 0.0, 0.0), Vec3::unit_z(), 0.5);
        let graze = round(Point3::new(0.0, 0.0, 1.0), Vec3::unit_x(), FRAC_1_SQRT_2);
        // The two sections by arc length at the node, to first order.
        let on_post = |s: f64| {
            let t = s * FRAC_1_SQRT_2;
            Point3::new(t.sin().powi(2), t.sin() * t.cos(), t.sin())
        };
        let on_graze = |s: f64| {
            let x = s * FRAC_1_SQRT_2;
            let z = 0.5 + x * FRAC_1_SQRT_2;
            Point3::new(x, (z * z - x * x).sqrt(), z)
        };
        let read = |at: &dyn Fn(f64) -> Point3<f64>, partner: &Surface<f64>, off: f64| {
            let carrier = NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.999, 1.0, 1.0], 1).unwrap(),
                vec![at(0.1), at(1e-4), at(off * band.zero())],
                vec![1.0; 3],
            )
            .unwrap();
            cube_ends(&CoverBase::of(&carrier), (&cone, partner), (band, 1.0))
        };
        for (what, at, partner) in [
            ("the apex", &on_post as &dyn Fn(f64) -> Point3<f64>, &post),
            ("the crossing", &on_graze, &graze),
        ] {
            for off in [0.0, 0.9, -0.9] {
                let read = read(at, partner, off);
                assert!(
                    matches!(read, [CubeEnd::Arc, CubeEnd::Node(_)]),
                    "{off} ε short of {what}: {read:?}"
                );
            }
            for off in [1.1, 3.0, 35.0, -1.1, -3.0, -35.0] {
                assert_eq!(
                    read(at, partner, off),
                    [CubeEnd::Arc; 2],
                    "{off} ε short of {what}"
                );
            }
        }
    }

    /// **A node read in a box is within ε of an end where the box's
    /// farthest point is** (`stands_within`), as a distance in space: a box
    /// from the end to `0.9 ε` off it is, one on to `1.1 ε` is not though it holds the end, and a corner `0.8 ε` off along each
    /// of two axes, `1.13 ε` away, is not. Red under the box's nearest
    /// point or its middle read for its farthest, and under the greatest
    /// axis read for the distance.
    #[test]
    fn a_nodes_box_stands_within_eps_by_its_farthest_point() {
        use crate::ssi::{enclose::Box3, node::stands_within};
        use geom_core::{Band, Point3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let end = Point3::new(0.0, 0.0, 0.0);
        let to = |x: f64, y: f64| {
            let far = Point3::new(x * band.zero(), y * band.zero(), 0.0);
            stands_within(Box3::between(end, far), Box3::between(end, end), band)
        };
        assert!(to(0.9, 0.0) && to(-0.9, 0.0));
        assert!(!to(1.1, 0.0) && !to(0.0, -1.1));
        assert!(!to(0.8, 0.8));
    }

    /// **The pad narrows toward the node in proportion to the distance**
    /// (`NodeCubes::pad`): a box twice as far from the node is padded
    /// twice as wide, at the ℝ³ share of the chart's, and never past the
    /// rung. Red under a pad read off the cube's width, not the box's
    /// distance from the node.
    #[test]
    fn the_pad_beside_a_node_is_its_share_of_the_distance() {
        let cubes = NodeCubes {
            at: [None, Some((bx((0.0, 0.0), (0.0, 0.0)), 1.0))],
        };
        let near = cubes.pad(bx((3.0, 4.0), (0.0, 0.0)), 10.0);
        let far = cubes.pad(bx((6.0, 8.0), (0.0, 0.0)), 10.0);
        let share = super::NODE_PAD_SHARE_R3 * super::NODE_PAD_SHARE;
        assert!((near - 3.0 * share).abs() < 1e-15, "{near}");
        assert!((far - 2.0 * near).abs() < 1e-15, "{far}");
        assert_eq!(cubes.pad(bx((6.0, 8.0), (0.0, 0.0)), 0.01), 0.01);
    }
}

/// The frame an edge's second reading is taken in ([`SeatedPair`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod seated_pair_rows {
    use super::super::enclose::{implicit_enclosure, implicit_gradient_enclosure};
    use super::{Box3, SeatedPair};
    use geom::{Cone, ConeSlope, Frame, NurbsCurve3, Radius, RingTorus, Surface};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Tol, Vec3};
    use test_utils::fuzz::Rng;

    fn point(x: f64) -> Interval {
        Interval::from_bounds(x, x)
    }

    fn vector(rng: &mut Rng, reach: f64) -> Vec3<f64> {
        let mut one = || rng.range(-reach, reach);
        Vec3::new(one(), one(), one())
    }

    /// A surface of the kind `kind` near `near`, standing any way.
    #[allow(
        clippy::disallowed_methods,
        reason = "a test fixture states its frame raw (clippy.toml, the frame mints)"
    )]
    fn surface(rng: &mut Rng, kind: u32, near: Point3<f64>) -> Surface<f64> {
        let tol = Tol::witness();
        let axis = vector(rng, 1.0).normalize();
        let frame = Frame::new(near + vector(rng, 1.0), axis, axis.orthonormal_basis().0);
        match kind {
            0 => Surface::Plane { frame },
            1 => Surface::Cylinder {
                frame,
                radius: Radius::fixture(rng.range(0.1, 2.0), tol),
            },
            2 => Surface::Sphere {
                frame,
                radius: Radius::fixture(rng.range(0.1, 2.0), tol),
            },
            3 => Surface::Torus {
                frame,
                ring: RingTorus::fixture(rng.range(1.0, 2.0), rng.range(0.05, 0.9), tol),
            },
            _ => Surface::Cone(Cone::at_apex(
                frame,
                ConeSlope::fixture_half_angle(rng.range(0.1, 1.3)),
            )),
        }
    }

    /// **The pair and the carrier in the frame are the pair and the carrier**:
    /// at places along the carrier each surface's equation, its gradient's
    /// length and the angle of the two gradients read alike in the world and
    /// in the frame, near the world's origin and 2 km off.
    #[test]
    fn the_frame_holds_the_pair() {
        let mut rng = Rng::from_seed(0x5ea7);
        let mut seated = 0;
        for case in 0..200_u32 {
            let far = [1.0, 1.0, 50.0, 2000.0][case as usize % 4];
            let near = Point3::origin() + vector(&mut rng, far);
            let pair = [case / 4 % 5, case / 20 % 5].map(|kind| surface(&mut rng, kind, near));
            let points: Vec<_> = (0..6).map(|_| near + vector(&mut rng, 1.5)).collect();
            let net =
                NurbsCurve3::interpolate_with_params(&points, 3, &[0.0, 0.2, 0.4, 0.6, 0.8, 1.0])
                    .unwrap();
            let Some(there) = SeatedPair::of(&net, (&pair[0], &pair[1])) else {
                continue;
            };
            seated += 1;
            for k in 0..=12 {
                let t = point(f64::from(k) / 12.0);
                let p = net.eval(f64::from(k) / 12.0);
                // The world's place is one rounding of the curve's.
                let p = Box3::point_of(p.map(point));
                let q = Box3::point_of(there.net.eval(t));
                let alike = |what: &str, a: Interval, b: Interval| {
                    let loose = 1e-10 * (1.0 + far) * (1.0 + a.hi().abs());
                    assert!(
                        a.lo() <= b.hi() + loose && b.lo() <= a.hi() + loose,
                        "case {case}, {what} at {k}: {a:?} against {b:?}"
                    );
                };
                for (s, z) in pair.iter().zip(&there.pair) {
                    alike(
                        "equation",
                        implicit_enclosure(s, p),
                        implicit_enclosure(z, q),
                    );
                }
                let [[a, b], [c, d]] = [
                    pair.each_ref().map(|s| implicit_gradient_enclosure(s, p)),
                    there
                        .pair
                        .each_ref()
                        .map(|s| implicit_gradient_enclosure(s, q)),
                ];
                let dot =
                    |a: [Interval; 3], b: [Interval; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                alike("first gradient", dot(a, a), dot(c, c));
                alike("second gradient", dot(b, b), dot(d, d));
                alike("angle", dot(a, b), dot(c, d));
            }
        }
        assert!(seated > 150, "FIXTURE: {seated} of 200 pairs have a frame");
    }
}
