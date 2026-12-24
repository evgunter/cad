//! The signed winding of a planar boundary around a normal — the
//! `LoopWindingRead::RingRun` predicate, stated once for the `topo` sites
//! that ask it. Of a stored loop: the merge's role assigner
//! (`merge_faces`' `merged_outline_ring`), which ASSIGNS outer/ring
//! roles by it; tier 3's check 6 planar arm (`validate`), which
//! FALSIFIES a stored role and sense by it; the splitter's
//! `splitting::section_loops::loop_sense`, which reads a section loop's
//! role; and the chord joiner's `loop_holds_outer`, which reads
//! which side of a one-site loop holds a face's outer. Of an OPEN run
//! closed by the chord the join will mint: the boolean join's ring lane
//! (`boolean::join::ring_run_turn`), to pick an island's new outer
//! boundary, and the fate cut's (`boolean::fate`), to pick the outer
//! loop of the piece a kept edge closes in a ring; of the one closed
//! curve such a cut mints, the same. Of a spline face's loops in its
//! `(u, v)` chart: tier 3's check 6 spline reading
//! (`crate::spline_trim::chart_side`), which reads the chart's chains
//! itself and decides their metered area through this module's ladder
//! ([`winding_refined`]). One home is what keeps them from answering
//! about different carrier sets, by different claims, or by different
//! arithmetic.
//!
//! The ring lane asks here only of a run that no record of the operation
//! shows going back along its own chord (`boolean::join`'s
//! `folds_back`): one that does encloses nothing, and has no winding to
//! read. A `Zero` on a run it does ask of is one the band cannot tell
//! from a run with no inside, and that lane then asks whether the run's
//! corners stand on the chord (`corners_on_chord`), and refuses it where
//! they do not.
//!
//! # Dimension (audit F4, `docs/predicate-dimension-audit.md`)
//!
//! The canonical statement for every site. The margin is the
//! plane's Newell functional — twice the enclosed signed area, an AREA
//! (m²) — and ε is a point deviation (D4), so the decided margin
//! divides it by the region's boundary PERIMETER `P`. `2A/P` is the
//! region's MEAN WIDTH — exactly the deviation the winding sign is
//! about: the distance the boundary would have to move to sweep the
//! enclosed region away. A margin above ε says "this boundary encloses
//! material no ε-scale point perturbation can unwind"; one below it
//! says the region is thinner than the model's own resolution.
//! Precedent: the splitter's `SplitJoinRead::SectionArea` (2|A|/P, the same mean width).
//!
//! `P` is the closed region's own boundary: each half-edge contributes
//! its arc length (below), and an open run's closing curve is one more
//! edge of the region, read by the same per-edge terms.
//!
//! # The carriers this answers about
//!
//! Every carrier an edge holds, and a null-edge scaffold, which is its
//! zero-length chord. Which reading each takes is `geom_brep`'s table
//! (`props::segment_kind`), beside the vector-area integrals the terms
//! come from, so this sum names no carrier set of its own:
//!
//! - a **line** is its chord;
//! - a **circle**, an **ellipse** and a **non-rational spline** of a
//!   degree the exact rule covers have a closed form at the body's
//!   scalar (`props::closed_segment_term`; the conic's is derived
//!   below, the spline's is Gauss per knot span, exact for its
//!   polynomial integrand);
//! - a **spiric**, a **rational spline** and a non-rational one past
//!   that rule's degrees have no closed form, and are read by a
//!   certified enclosure of the same quantity (`props::SegmentQ`:
//!   `props::spiric`'s for the spiric, `props::rational_rim`'s for a
//!   spline), refinable by its piece count. A cycle carrying one is
//!   summed at the interval scalar over those enclosures, refined until
//!   the sign is decided, and escalates where the finest count leaves
//!   it in the band ([`Body::enclosed_winding`]). A scalar that does not
//!   certify (a dual) has no lift to that scalar, so there the cycle has
//!   no winding ([`Unwound::Uncertified`]).
//!
//! Every curved edge's term is one quantity, its **bulge**: twice the
//! vector area between the edge as traversed and its chord, which is
//! the edge's vector area about its own start point. Only its component
//! along the normal is read, so an edge standing off the plane (a fitted
//! chord, within its pad) is wound as its projection on the plane, and
//! its height off it drops out exactly.
//!
//! For the conic carriers the enclosed vector area decomposes EXACTLY,
//! per edge — a substitution, not an approximation:
//!
//! ```text
//!   2·A⃗ = Σ_edges       (p_prev − p₀) × (p − p₀)      [chord Newell]
//!        + Σ_conic-edges axis · sa·sb · (Δ − sin Δ)    [bulge]
//! ```
//!
//! A circular arc of radius `R` spanning signed angle `Δ` cuts off a
//! circular segment of area `R²(Δ − sin Δ)/2` between itself and its
//! chord; twice that is `R²(Δ − sin Δ)`, which is the cross-sum's own
//! `2A` convention, and it is ODD in `Δ` — so it carries the traversal
//! sign the winding question is about. The ellipse is the circle's
//! affine image, which scales every area by `major·minor/R²`, giving
//! `sa·sb`. The chord term is untouched for every edge, so the bulge is
//! a CORRECTION on a chord polygon and a mixed Line+Circle cycle needs
//! no case split beyond the per-edge carrier match.
//!
//! The perimeter lever moves with the area: each curved edge contributes
//! an upper bound on its length over its own stretch
//! (`geom::carrier_speed::length_hi`) — a circle's exact arc length; an
//! ellipse's and a spline's speed bounds summed piece by piece over the
//! edge's interval; a spiric's piecewise length bound. An over-large `P`
//! understates the width, and that is not a safe side: a margin it
//! brings under ε is decided `Zero`, a region read as having no area,
//! and one it leaves in the band escalates. So no edge is charged for
//! its whole carrier's fastest stretch.
//!
//! A LINE-ONLY cycle is decided with exactly the chord arithmetic and
//! accumulation order: the correction block is structurally skipped,
//! not zero-added into a reordered sum.
//!
//! A cycle whose perimeter is exactly zero — every vertex coincident —
//! divides `0/0`, poisons, and escalates: a loop with no extent has no
//! winding to report.
//!
//! # Orientation (S10)
//!
//! The margin multiplies two differently-sourced signs and needs
//! exactly ONE of them threaded. `normal` must be the face's OUTWARD
//! normal: the caller folds the sense into the chart normal exactly
//! once, through [`crate::face_normal`]'s door, and the sum here is
//! left alone. The sum is built from the STORED traversal order, which
//! `revert` reverses in the same breath as it flips the sense bit, so
//! it changes sign on its own. Threading the sense onto both factors
//! would cancel (the classic double-count); threading neither would
//! make "counterclockwise about the outward normal" mean "about the
//! chart normal", the opposite statement on a reversed face.

use geom::Curve3;
use geom_brep::props::{
    NoTermAt, SegmentKind, SegmentQ, SegmentTerm, closed_segment_term, segment_kind,
};
use geom_core::decision::Escalation;
use geom_core::{Decided, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::body::Body;
use crate::entity::{EntityId, HalfEdgeKey, LoopKey, VertexKey};
use crate::live::{NoArea, linked};
use crate::null::EdgeExtent;
use crate::props::QuadLaneOf;

geom_core::decisions! {
    /// Which way a loop winds.
    pub enum LoopWindingRead {
        /// Which way a ring's run winds about its face.
        ///
        /// The winding decision's predicate name: the K-stats key
        /// its margin is recorded under, and the name an escalation
        /// of it carries. Every margin under it is a length in
        /// metres: a plane's mean width `2A/P`, and a spline
        /// chart's `2A·lever/P`, its chart mean width taken to
        /// metres by the least stretch over the region
        /// (`crate::spline_trim::chart_side`).
        RingRun,
        /// A coarser enclosure of the winding settles it.
        EnclosureRefine,
    }
}

/// [`Body::planar_run_winding_decided`]'s refusal: the run's walk from
/// its first half came back round to it without reaching its last, so
/// the two are not one cycle's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RunMissesEnd;

/// What [`Body::planar_loop_winding_decided`] reads of a loop, `W` the
/// winding when one is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LoopWinding<W> {
    /// A point loop ([`crate::live`]): a lone vertex, or placeholders
    /// alone, which bounds no area.
    Empty,
    /// A cycle the kernel does not wind (module docs), and why.
    Unsupported(Unwound),
    /// The winding of a cycle the kernel reads.
    Wound(W),
}

/// **Why a cycle has no winding here** (module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unwound {
    /// An edge read by its enclosure alone (a spiric, a rational
    /// spline, a non-rational one past the exact rule's degrees) that
    /// has none: at a scalar that does not certify
    /// ([`crate::props::AtRestPolicy::quad_lane`]), where the enclosure
    /// does not build (`SegmentQ::of`'s `None`), or over a span it does
    /// not read at any piece count (`SegmentQ::term`'s refusal: a spiric's
    /// descending span, or one with a piece whose `f` is not certified
    /// positive). Its bulge is read only through the certified
    /// enclosure, never as its chord.
    Uncertified,
    /// An edge is a self-loop whose curve has not arrived: it will bound
    /// area, so its zero-length chord is no reading of it.
    Undescribed,
}

/// A winding as the sum reads it: the decided sign, its escalation, or
/// why the cycle has none.
pub(crate) type Winding = Result<Result<Decided, Indeterminate>, Unwound>;

/// The piece counts an enclosed bulge is taken at, coarse to fine: each
/// refines the last where the winding it reads is undecided.
const ENCLOSURE_PIECES: [usize; 4] = [16, 128, 1024, 8192];

/// A curve as one traversal reads it: its carrier and the interval it
/// spans, and whether the traversal runs with the carrier's parameter.
pub(crate) type Traversed<'a, T> = ((&'a Curve3<T>, (T, T)), bool);

/// The curve that closes an open run from the run's end back to its
/// start: the straight chord, or a curve the caller has (the boolean
/// join's ring lane hands over the chord it will mint). A closing curve
/// is one more edge of the region: its bulge joins the area and its arc
/// length the lever, by the same per-edge terms as every run edge's.
#[derive(Debug, Clone, Copy)]
pub(crate) enum RunClosing<'a, T: Real> {
    /// The straight chord.
    Straight,
    /// The carrier and its interval, already running from the run's end
    /// to its start with increasing parameter.
    Curve(&'a Curve3<T>, (T, T)),
}

impl<'a, T: Real> RunClosing<'a, T> {
    /// The closing a chord spec states: `None` is the straight chord.
    pub(crate) fn of(spec: Option<&'a geom_brep::EdgeCurveSpec<T>>) -> Self {
        match spec {
            None => RunClosing::Straight,
            Some(s) => RunClosing::Curve(&s.carrier, (s.param_start, s.param_end)),
        }
    }
}

/// How a winding's traversed halves close into the region it is read
/// of.
#[derive(Debug, Clone, Copy)]
enum Closing<'a, T: Real> {
    /// A stored cycle: the last half ends where the first starts.
    Cycle,
    /// An open run, closed from the last half's end back to the first
    /// half's start.
    Run(RunClosing<'a, T>),
}

/// What the sum reads of one traversed half: its start point, and its
/// certified curve as traversed (`None` for a null-edge scaffold, which
/// is its chord).
pub(crate) type Step<'a, T> = (Point3<T>, Option<Traversed<'a, T>>);

impl<T: crate::props::AtRestPolicy> Body<T> {
    /// The signed winding of cycle loop `l` around `normal` (module
    /// docs): `Positive` is counterclockwise about the normal
    /// (interior-left), `Negative` clockwise, `Zero` no signed area,
    /// `Err` an in-band margin.
    ///
    /// `None` — no predicate is asked — for a point loop, which bounds no
    /// area, and for a cycle the sum does not
    /// wind ([`Unwound`]). There is no narrower reach to ask for: every
    /// reader answers on the one carrier set, which is what keeps them
    /// from disagreeing about which loops have a winding.
    pub(crate) fn planar_loop_winding(
        &self,
        l: LoopKey,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Option<Result<Sign, Indeterminate>> {
        match self.planar_loop_winding_decided(l, normal, band) {
            LoopWinding::Empty | LoopWinding::Unsupported(_) => None,
            LoopWinding::Wound(w) => Some(w.map(|d| d.sign)),
        }
    }

    /// [`Body::planar_loop_winding`], keeping the margin the sign was
    /// decided on (a caller that refuses a zero winding quotes it,
    /// [`geom_core::k_stats::decide_reported`]) and telling a point
    /// loop from a cycle it does not wind. What the loop is
    /// [`Body::area_cycle`] says; a null edge on a cycle with extent is
    /// wound as its chord.
    ///
    /// # Panics
    ///
    /// Where `l`, a key every caller read out of the body, or a record
    /// the walk reads from it does not resolve, the cycle does not close,
    /// or a member's edge does not claim it (D2 row 4).
    #[track_caller]
    pub(crate) fn planar_loop_winding_decided(
        &self,
        l: LoopKey,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> LoopWinding<Result<Decided, Indeterminate>> {
        let cycle = match self.area_cycle(l) {
            Ok(area) => area.cycle_loop().cycle(),
            Err(NoArea::Point) => return LoopWinding::Empty,
            Err(NoArea::Undescribed) => {
                return LoopWinding::Unsupported(Unwound::Undescribed);
            }
            Err(NoArea::Torn) => self.torn_loop(l),
        };
        match self.winding_of_halves(&cycle, Closing::Cycle, normal, band) {
            Ok(w) => LoopWinding::Wound(w),
            Err(why) => LoopWinding::Unsupported(why),
        }
    }

    /// The signed winding around `normal` of the open run `h1 → h2` —
    /// the `next`-order arc from `h1` through `h2` — closed by `closing`
    /// from `h2`'s end back to `h1`'s start: the region the boolean
    /// join's ring lane walls off as an island's new face
    /// (`boolean::join::ring_run_turn`). The sum, the carrier set and the
    /// claim are [`Body::planar_loop_winding_decided`]'s; the closing
    /// curve is the one thing a run adds. `Ok(Err(_))` for a run the sum
    /// does not wind, as for a cycle; [`RunMissesEnd`]
    /// when `next` comes back to `h1` without reaching `h2`.
    ///
    /// # Panics
    ///
    /// As [`Body::planar_loop_winding_decided`], `h1` being a key the
    /// caller read out of the body.
    #[track_caller]
    pub(crate) fn planar_run_winding_decided(
        &self,
        (h1, h2): (HalfEdgeKey, HalfEdgeKey),
        closing: RunClosing<'_, T>,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Result<Winding, RunMissesEnd> {
        crate::live::proven(&self.half_edges, h1, EntityId::HalfEdge);
        let run = self
            .winding_walk(h1, EntityId::HalfEdge(h1), "next", |he, _| he == h2)
            .ok_or(RunMissesEnd)?;
        Ok(self.winding_of_halves(&run, Closing::Run(closing), normal, band))
    }

    /// The signed winding around `normal` of the region one closed curve
    /// bounds, run with its parameter: the cycle of the one edge a fate
    /// cut will mint along it (`boolean::fate::circular`), by
    /// [`Body::planar_loop_winding_decided`]'s sum and claim.
    pub(crate) fn closed_curve_winding(
        (carrier, params): (&Curve3<T>, (T, T)),
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Winding {
        let start = carrier.eval(params.0);
        let step = (start, Some(((carrier, params), true)));
        Self::winding_of_steps(&[step], start, None, false, normal, band)
    }

    /// The halves from `first` (`holder`'s field `field`) in `next`
    /// order through the first `he` with `last(he, next)`, each a link of
    /// the one before. `None` when the walk comes back to `first` first.
    ///
    /// # Panics
    ///
    /// Where a link does not resolve, or the walk does not come back to
    /// `first` within the arena's length (D2 row 4).
    #[track_caller]
    fn winding_walk(
        &self,
        first: HalfEdgeKey,
        holder: EntityId,
        field: &'static str,
        last: impl Fn(HalfEdgeKey, HalfEdgeKey) -> bool,
    ) -> Option<Vec<HalfEdgeKey>> {
        let cap = self.half_edges.len();
        let mut walk = Vec::new();
        let (mut he, mut holder, mut field) = (first, holder, field);
        loop {
            let next = linked(&self.half_edges, he, EntityId::HalfEdge, holder, field).next;
            walk.push(he);
            if last(he, next) {
                return Some(walk);
            }
            if next == first {
                return None;
            }
            assert!(
                walk.len() < cap,
                "the next walk from {} does not come back to it within the arena's length: {}",
                EntityId::HalfEdge(first),
                crate::body::WALKS_CLOSE
            );
            (he, holder, field) = (next, EntityId::HalfEdge(he), "next");
        }
    }

    /// The point of vertex `v`, `holder`'s field `field`.
    #[track_caller]
    fn winding_point(&self, v: VertexKey, holder: EntityId, field: &'static str) -> Point3<T> {
        self.linked_vertex_point(v, holder, field)
    }

    /// **The winding sum** (module docs) over `halves` in order, closed
    /// as `closing` says — the one statement of it. A cycle carrying an
    /// edge read by its enclosure alone is summed at the interval scalar
    /// ([`Body::enclosed_winding`]); every other at `T`.
    ///
    /// A null-edge scaffold is wound as its chord: it states no carrier,
    /// and `Body::mev_null` mints its far vertex on a copy of its near
    /// vertex's point, so the chord is the whole of the zero-length edge
    /// (the chord joiner reads it the same way — zero-length, ON). The
    /// boolean join's ring run starts and ends on one.
    fn winding_of_halves(
        &self,
        halves: &[HalfEdgeKey],
        closing: Closing<'_, T>,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Winding {
        let mut walked: Vec<Step<'_, T>> = Vec::with_capacity(halves.len());
        let closing_curve = match closing {
            Closing::Run(RunClosing::Curve(carrier, params)) => Some(((carrier, params), true)),
            Closing::Cycle | Closing::Run(RunClosing::Straight) => None,
        };
        for &he in halves {
            let hd = crate::live::proven(&self.half_edges, he, EntityId::HalfEdge);
            let edge = self.linked_edge(hd.edge, EntityId::HalfEdge(he), "edge");
            let claim = edge.record().claim(he).unwrap_or_else(|| {
                unreachable!(
                    "{}'s edge {} does not claim it in either slot: on a tier-1-valid body \
                     an edge claims the two half-edges that name it",
                    EntityId::HalfEdge(he),
                    EntityId::Edge(hd.edge)
                )
            });
            if edge.curve().extent(|| true) == EdgeExtent::Undescribed {
                return Err(Unwound::Undescribed);
            }
            let curve = edge.certified();
            walked.push((
                self.winding_point(hd.start, EntityId::HalfEdge(he), "start"),
                curve.map(|c| ((c.carrier(), c.params()), claim.plus)),
            ));
        }
        let Some(&last) = halves.last() else {
            unreachable!("a walk holds its first half")
        };
        // Where the last half ends: the first half's start on a cycle,
        // the run's own end on an open run.
        let end = match closing {
            Closing::Cycle => walked[0].0,
            Closing::Run(_) => {
                let next = crate::live::proven(&self.half_edges, last, EntityId::HalfEdge).next;
                let end = linked(
                    &self.half_edges,
                    next,
                    EntityId::HalfEdge,
                    EntityId::HalfEdge(last),
                    "next",
                );
                self.winding_point(end.start, EntityId::HalfEdge(next), "start")
            }
        };
        let open = matches!(closing, Closing::Run(_));
        Self::winding_of_steps(&walked, end, closing_curve, open, normal, band)
    }

    /// [`Body::winding_of_halves`] over the steps it walked: `end` where
    /// the last ends, `closing` an open run's closing curve (`open`; a
    /// straight closing is `None`).
    fn winding_of_steps(
        walked: &[Step<'_, T>],
        end: Point3<T>,
        closing: Option<Traversed<'_, T>>,
        open: bool,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Winding {
        let enclosed =
            |&((carrier, _), _): &Traversed<'_, T>| segment_kind(carrier) == SegmentKind::Enclosed;
        if walked
            .iter()
            .filter_map(|(_, c)| c.as_ref())
            .chain(&closing)
            .any(enclosed)
        {
            return Self::enclosed_winding(walked, end, closing, open, normal, band);
        }
        let points: Vec<_> = walked
            .iter()
            .map(|&(p, c)| (p, c.and_then(|(c, fwd)| closed_segment_term(c, fwd))))
            .collect();
        let closing_term = closing.and_then(|(c, fwd)| closed_segment_term(c, fwd));
        let (area, perimeter) = winding_sum(&points, end, closing_term, open, normal);
        Ok(crate::validate::decide_reported(
            LoopWindingRead::RingRun,
            Margin::over_lever(area, perimeter),
            band,
        )
        .map_err(Escalation::erased))
    }

    /// [`Body::winding_of_halves`] for a cycle carrying an edge read by
    /// its enclosure alone ([`SegmentKind::Enclosed`]): the sum at the
    /// interval scalar, every point and carrier lifted by the scalar's
    /// certified lane and each edge built once ([`SegmentQ::of`]), a
    /// spiric's or a spline's bulge its certified enclosure at
    /// [`ENCLOSURE_PIECES`]' counts in turn, until the winding is decided
    /// (**`LoopWindingRead::EnclosureRefine`**: the same margin, read
    /// where a finer enclosure may yet decide it). A count at which an
    /// edge has no term (a spiric piece whose `f` is not certified
    /// positive) reads nothing, and the next is tried; with none at the
    /// finest the cycle is [`Unwound::Uncertified`], as it is where an
    /// edge's enclosure does not build. An enclosure still undecided at
    /// the finest count escalates. A scalar with no certified lane (a
    /// dual) has no winding here.
    fn enclosed_winding(
        walked: &[Step<'_, T>],
        end: Point3<T>,
        closing: Option<Traversed<'_, T>>,
        open: bool,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Winding {
        let lane = T::quad_lane().ok_or(Unwound::Uncertified)?;
        lane.enclosed_winding(walked, end, closing, open, normal, band)
    }
}

/// [`Body::enclosed_winding`] with the lane in hand: the lift of every
/// point and carrier through it, and the refinement of the interval sum.
pub(crate) fn enclosed_winding_with<T: geom_core::Certifies>(
    lane: crate::props::QuadLane<T>,
    walked: &[Step<'_, T>],
    end: Point3<T>,
    closing: Option<Traversed<'_, T>>,
    open: bool,
    normal: Vec3<T>,
    band: geom_core::Band,
) -> Winding {
    let point = |p: Point3<T>| Point3::new(lane.lift(p.x), lane.lift(p.y), lane.lift(p.z));
    let edge = |((c, (t0, t1)), fwd): Traversed<'_, T>| {
        let (carrier, span) = lane.lift_traversed(c, (t0, t1));
        SegmentQ::of((&carrier, span), fwd).ok_or(Unwound::Uncertified)
    };
    let lifted = walked
        .iter()
        .map(|&(p, c)| Ok((point(p), c.map(edge).transpose()?)))
        .collect::<Result<Vec<_>, Unwound>>()?;
    let closing = closing.map(edge).transpose()?;
    let normal = Vec3::new(
        lane.lift(normal.x),
        lane.lift(normal.y),
        lane.lift(normal.z),
    );
    // An edge with no term at `pieces` would be summed as its chord:
    // that count reads nothing, and the finest refuses.
    let margin = |pieces| {
        let term = |edge: &Option<SegmentQ>| match edge {
            None => Ok(None),
            Some(edge) => edge.term(pieces).map_err(|NoTermAt| Unwound::Uncertified),
        };
        let points = lifted
            .iter()
            .map(|(p, c)| Ok((*p, term(c)?)))
            .collect::<Result<Vec<_>, Unwound>>()?;
        let (area, perimeter) = winding_sum(&points, point(end), term(&closing)?, open, normal);
        Ok::<_, Unwound>(Margin::over_lever(area, perimeter))
    };
    winding_refined(&ENCLOSURE_PIECES, margin, band, true)
}

/// **A winding read off enclosures refined to a decision**: the margin
/// `margin` reads at each of the caller's `rungs` in turn, coarse to fine
/// (a planar cycle's [`ENCLOSURE_PIECES`], a chart's halvings), decided as `LoopWindingRead::RingRun` at the first count where it
/// decides (**`LoopWindingRead::EnclosureRefine`**: the same margin, read
/// where a finer enclosure may yet decide it), else at the finest, where
/// a margin in band is `Zero` and an undecided one escalates. A count at
/// which `margin` reads nothing is passed over; at the finest its error
/// is the answer. The one ladder for a loop's signed area metered by its
/// perimeter: a planar cycle's enclosed bulges here, and a spline face's
/// loops in its chart (`crate::spline_trim::chart_side`), whose rungs
/// are its curved pieces' halvings and its window's tile depths.
///
/// `zero_settles`: whether a coarse rung's `Zero` decides. A planar
/// cycle's margin only tightens round its value, so a coarse `Zero`
/// stands; a chart's is a lower bound on a width that a finer tiling
/// raises, so there a coarse rung decides only a side.
pub(crate) fn winding_refined<R: Copy, E>(
    rungs: &[R],
    mut margin: impl FnMut(R) -> Result<Margin<geom_core::Interval>, E>,
    band: geom_core::Band,
    zero_settles: bool,
) -> Result<Result<Decided, Indeterminate>, E> {
    let Some((&finest, coarser)) = rungs.split_last() else {
        unreachable!("every caller's rungs are a non-empty constant")
    };
    for &pieces in coarser {
        let Ok(read) = margin(pieces) else {
            continue;
        };
        if crate::validate::decide(LoopWindingRead::EnclosureRefine, read, band)
            .is_ok_and(|sign| zero_settles || sign != geom_core::Sign::Zero)
        {
            return Ok(
                crate::validate::decide_reported(LoopWindingRead::RingRun, read, band)
                    .map_err(Escalation::erased),
            );
        }
    }
    Ok(
        crate::validate::decide_reported(LoopWindingRead::RingRun, margin(finest)?, band)
            .map_err(Escalation::erased),
    )
}

/// **The winding sum's area and perimeter** (module docs), at any
/// scalar: `points` each traversed half's start and its curved term
/// (its bulge and length; `None` for a chord), `end`
/// where the last half ends, `closing` an open run's closing curve's
/// term (`None` for a cycle, or a straight closing). The area is the
/// Newell sum's component along `normal`, the bulges added once after
/// it, so a line-only cycle keeps the chord sum.
fn winding_sum<S: Real>(
    points: &[(Point3<S>, Option<SegmentTerm<S>>)],
    end: Point3<S>,
    closing: Option<SegmentTerm<S>>,
    open: bool,
    normal: Vec3<S>,
) -> (S, S) {
    let Some(&(p0, _)) = points.first() else {
        unreachable!("a walk holds its first half")
    };
    let mut newell = Vec3::new(S::zero(), S::zero(), S::zero());
    // The F4 metering lever: the boundary's own length, accumulated
    // with the area — a chord per straight edge, an arc length per
    // curve, the closing curve included.
    let mut perimeter = S::zero();
    for (i, &(p, term)) in points.iter().enumerate() {
        let next = points.get(i + 1).map_or(end, |w| w.0);
        if i + 1 < points.len() || open {
            newell = newell + (p - p0).cross(next - p0);
        }
        perimeter = perimeter
            + match term {
                Some(term) => term.length,
                None => (next - p).norm(),
            };
    }
    if open {
        perimeter = perimeter
            + match closing {
                Some(term) => term.length,
                None => (end - p0).norm(),
            };
    }
    // The curved correction, summed on its own and added once, so the
    // chord sum is never re-associated.
    let mut bulges = points
        .iter()
        .filter_map(|&(_, t)| t)
        .chain(closing)
        .peekable();
    if bulges.peek().is_some() {
        let bulge = bulges.fold(Vec3::new(S::zero(), S::zero(), S::zero()), |acc, term| {
            acc + term.bulge
        });
        newell = newell + bulge;
    }
    (normal.dot(newell), perimeter)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spiric_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_rows;
