//! **Which way a loop turns on a plane or a cylinder's wall**
//! (`docs/DESIGN.md` `[topology.operators]`), for every site that asks it
//! there. The sites:
//!
//! - of a stored loop: the merge's role assigner (`merge_faces`'
//!   `merged_outline_ring`), which assigns outer and ring roles by it;
//!   tier 3's check 6 planar arm (`validate`), which falsifies a stored
//!   role and sense by it; the splitter's
//!   `splitting::section_loops::loop_sense`; the chord joiner's
//!   `loop_holds_outer`; and, through
//!   [`Construct::planar_loop_winding`](crate::construction::Construct::planar_loop_winding),
//!   the sweep's contact cap (`blend::open::contact`), which tells the
//!   cap from the ring by the turns of its two loops;
//! - of an open run closed by the chord an operation will mint: the
//!   boolean join's ring lane (`boolean::join::ring_run_turn`) and the
//!   fate cut's ring (`boolean::fate`); and of the one closed curve such
//!   a cut mints;
//! - of an open run on a cylinder's wall, closed by the section that the
//!   join will mint: the same ring lane, through
//!   `chord_join::chart_island_region`. The wall is unrolled into a plane
//!   ([`wall`]), and the run is read there as any other.
//!
//! One home is what keeps them from answering about different carriers,
//! by different claims or by different arithmetic. [`turn`] reads the
//! turn and says what proves it. This page says what a loop is to it.
//!
//! # Why each loop bounds a region
//!
//! The reader takes a loop to wind round no point twice and round none
//! the other way ([`turn`], "What a loop is held to"). What makes it so:
//!
//! - *a stored loop of a face*, for the merge, check 6, the chord
//!   joiner and the contact cap: a face's loops bound it, and the operators and the merge
//!   keep them from crossing. Check 6 is asked of a body that may break
//!   this. There a loop with one turn too many reads as its area does,
//!   and one with no one turn is not read, and refuses;
//! - *a section loop*: it bounds a region of the plane that the solid
//!   fills;
//! - *a run and its chord*: the run is a stretch of one loop of a face,
//!   and the chord lies in that face, from the run's end to its start,
//!   and crosses none of the face's edges;
//! - *one closed curve*: a conic, or a spline cut of a face, crosses
//!   itself nowhere.
//!
//! A spline chart's winding is not read here yet:
//! `crate::spline_trim::chart_side` holds a mean width against ε, through
//! [`winding_refined`]
//! (`work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`).
//!
//! # What is left out of a loop
//!
//! An edge that the loop runs both ways bounds nothing, whoever minted
//! it, and is dropped before anything is measured; so is a null-edge
//! scaffold where its two ends are copies of one point
//! ([`EdgeExtent::Placeholder`]). A loop with nothing
//! left encloses nothing ([`LoopWinding::EnclosesNothing`]), and any
//! order it needs is the operation's record's. A loop that holds a
//! self-loop whose curve has not arrived will bound area, and has no
//! winding until it does ([`Unwound::Undescribed`]).
//!
//! # The carriers this answers about
//!
//! Every carrier an edge holds. Which reading each takes of the area is
//! `geom_brep`'s table (`props::segment_kind`), beside the vector-area
//! integrals the terms come from, so this page names no carrier set of
//! its own:
//!
//! - a **line** is its chord;
//! - a **circle**, an **ellipse** and a **non-rational spline** of a
//!   degree the exact rule covers have a closed form at the body's
//!   scalar (`props::closed_segment_term`; the conic's is derived below,
//!   the spline's is Gauss per knot span, exact for its polynomial
//!   integrand);
//! - a **spiric**, a **rational spline** and a non-rational one past
//!   that rule's degrees have no closed form, and are read by a
//!   certified enclosure of the same quantity (`props::SegmentQ`),
//!   refinable by its piece count ([`turn::EnclosedSum`]). A scalar that
//!   does not certify (a dual) has no lift to the interval scalar, so
//!   there the loop is read at its base, on the values it holds: a turn
//!   is one bit and has no tangent
//!   ([`crate::props::AtRestPolicy::turn_at_base`]).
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
//!   2·A⃗ = Σ_edges       (from − p₀) × (to − p₀)       [chord Newell]
//!        + Σ_conic-edges axis · sa·sb · (Δ − sin Δ)    [bulge]
//! ```
//!
//! A circular arc of radius `R` spanning signed angle `Δ` cuts off a
//! circular segment of area `R²(Δ − sin Δ)/2` between itself and its
//! chord; twice that is `R²(Δ − sin Δ)`, which is the cross-sum's own
//! `2A` convention, and it is ODD in `Δ` — so it carries the traversal
//! sign the winding question is about. The ellipse is the circle's
//! affine image, which scales every area by `major·minor/R²`, giving
//! `sa·sb`.
//!
//! The length charged beside the area is an upper bound for each curved
//! edge over its own stretch (`geom::carrier_speed::length_hi`): a
//! circle's exact arc length; an ellipse's and a spline's speed bounds
//! summed piece by piece; a spiric's piecewise length bound. An
//! over-large length can only make the area refuse.
//!
//! # Orientation (S10)
//!
//! The turn multiplies two differently-sourced signs and needs exactly
//! ONE of them threaded. `normal` must be the face's OUTWARD normal: the
//! caller folds the sense into the chart normal exactly once, through
//! [`crate::face_normal`]'s door. The loop is read in its STORED
//! traversal order, which `revert` reverses in the same breath as it
//! flips the sense bit, so the turn changes sign on its own. Threading
//! the sense onto both factors would cancel (the classic double-count);
//! threading neither would make "counterclockwise about the outward
//! normal" mean "about the chart normal", the opposite statement on a
//! reversed face.

use geom::Curve3;
use geom_core::decision::Escalation;
use geom_core::{Decided, Indeterminate, Margin, NonzeroSign, Real, Vec3};

use crate::body::Body;
use crate::entity::{EntityId, HalfEdgeKey, LoopKey};
use crate::live::{NoArea, linked};
use crate::null::EdgeExtent;

pub(crate) mod turn;
pub(crate) mod wall;

pub(crate) use turn::CHOICES;
use turn::{Carried, LoopTurnEdge, LoopTurnUnread, Region, Side};

geom_core::decisions! {
    /// Which way a loop winds in a spline face's chart.
    pub enum LoopWindingRead {
        /// Which way a spline face's loops wind in its chart.
        ///
        /// Its margin is a mean width in metres, `2A·lever/P`: the
        /// chart's, taken to metres by the least stretch over the region
        /// (`crate::spline_trim::chart_side`).
        RingRun,
        /// A coarser enclosure of the winding settles it.
        EnclosureRefine,
    }
}

/// [`Body::planar_run_winding`]'s refusal: the run's walk from
/// its first half came back round to it without reaching its last, so
/// the two are not one cycle's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RunMissesEnd;

/// What is read of a loop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LoopWinding {
    /// It encloses nothing: a point loop ([`crate::live`]), or a loop with
    /// no edge left once those it runs both ways are dropped (module
    /// docs).
    EnclosesNothing,
    /// A cycle the kernel does not wind (module docs), and why.
    Unsupported(Unwound),
    /// The turn of a loop the kernel reads: `Positive` counterclockwise
    /// about the normal (interior-left).
    Wound(Result<NonzeroSign, LoopTurnUnread>),
}

/// **Why a cycle has no winding here** (module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unwound {
    /// An edge read by its enclosure alone (a spiric, a rational
    /// spline, a non-rational one past the exact rule's degrees) that
    /// has none: where the enclosure does not build (`SegmentQ::of`'s
    /// `None`), or over a span it does not read at any piece count
    /// (`SegmentQ::term`'s refusal: a spiric's descending span, or one with
    /// a piece whose `f` is not certified positive). Its bulge is read only
    /// through the certified enclosure, never as its chord.
    Uncertified,
    /// An edge is a self-loop whose curve has not arrived: it will bound
    /// area, so its zero-length chord is no reading of it.
    Undescribed,
}

/// The piece counts an enclosed bulge is taken at, coarse to fine, a
/// spline's in each of its spans: each refines the last where the winding
/// it reads is undecided. What is asked is a sign, so the climb starts at
/// the fewest pieces there are, and a count that encloses nothing is
/// passed over for a finer one. The coarse counts add up to little beside
/// the one that a hard loop needs.
const ENCLOSURE_PIECES: [usize; 6] = [1, 4, 16, 128, 1024, 8192];

/// A curve as one traversal reads it: its carrier and the interval it
/// spans, and whether the traversal runs with the carrier's parameter.
pub(crate) type Traversed<'a, T> = ((&'a Curve3<T>, (T, T)), bool);

/// The curve that closes an open run from the run's end back to its
/// start: the straight chord, or a curve the caller has (the boolean
/// join's ring lane hands over the chord it will mint). A closing curve
/// is one more edge of the region.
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

/// What is left of a loop, and how many edges it runs both ways and so
/// leaves out (module docs).
type Sides<'a, T> = (Vec<Side<'a, T>>, usize);

impl<T: crate::props::AtRestPolicy> Body<T> {
    /// Which way loop `l` turns about `normal`, the face's OUTWARD
    /// normal (module docs). Every reader answers on the one carrier
    /// set, which is what keeps them from disagreeing about which loops
    /// have a winding.
    ///
    /// # Panics
    ///
    /// Where `l`, a key every caller read out of the body, or a record
    /// the walk reads from it does not resolve, the cycle does not close,
    /// or a member's edge does not claim it (D2 row 4).
    #[track_caller]
    pub(crate) fn planar_loop_winding(
        &self,
        l: LoopKey,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> LoopWinding {
        Self::winding_of(self.loop_sides(l), normal, band)
    }

    /// What is left of loop `l` (module docs): nothing, of a point loop.
    #[track_caller]
    fn loop_sides(&self, l: LoopKey) -> Result<Sides<'_, T>, Unwound> {
        let cycle = match self.area_cycle(l) {
            Ok(area) => area.cycle_loop().cycle(),
            Err(NoArea::Point) => return Ok((Vec::new(), 0)),
            Err(NoArea::Undescribed) => return Err(Unwound::Undescribed),
            Err(NoArea::Torn) => self.torn_loop(l),
        };
        self.sides_of(&cycle)
    }

    /// Which way the open run `h1 → h2` — the `next`-order arc from `h1`
    /// through `h2` — turns about `normal`, closed by `closing` from
    /// `h2`'s end back to `h1`'s start: the region the boolean join's
    /// ring lane walls off as an island's new face
    /// (`boolean::join::ring_run_turn`). It is
    /// [`Body::planar_loop_winding`]'s reading, the closing curve one
    /// more edge; a straight closing between two halves at one point
    /// closes nothing and is none.
    ///
    /// # Errors
    ///
    /// [`RunMissesEnd`] when `next` comes back to `h1` without reaching
    /// `h2`.
    ///
    /// # Panics
    ///
    /// As [`Body::planar_loop_winding`], `h1` being a key the caller read
    /// out of the body.
    #[track_caller]
    pub(crate) fn planar_run_winding(
        &self,
        (h1, h2): (HalfEdgeKey, HalfEdgeKey),
        closing: RunClosing<'_, T>,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> Result<LoopWinding, RunMissesEnd> {
        Ok(Self::winding_of(
            self.run_sides((h1, h2), closing)?,
            normal,
            band,
        ))
    }

    /// What is left of the run `h1 → h2` and its `closing` (module docs).
    #[track_caller]
    fn run_sides<'a>(
        &'a self,
        (h1, h2): (HalfEdgeKey, HalfEdgeKey),
        closing: RunClosing<'a, T>,
    ) -> Result<Result<Sides<'a, T>, Unwound>, RunMissesEnd> {
        let start = crate::live::proven(&self.half_edges, h1, EntityId::HalfEdge).start;
        let run = self.run_halves((h1, h2)).ok_or(RunMissesEnd)?;
        let end = self.half_end(h2);
        let curve = match closing {
            RunClosing::Curve(carrier, params) => Some(Carried::run(((carrier, params), true))),
            RunClosing::Straight => None,
        };
        let (mut sides, dropped) = match self.sides_of(&run) {
            Ok(sides) => sides,
            Err(why) => return Ok(Err(why)),
        };
        let point_of = |v| crate::live::proven(&self.vertices, v, EntityId::Vertex).point;
        if curve.is_some() || point_of(start) != point_of(end) {
            sides.push(Side {
                name: LoopTurnEdge::Closing,
                from: self.linked_vertex_point(end, EntityId::HalfEdge(h2), "end"),
                to: self.linked_vertex_point(start, EntityId::HalfEdge(h1), "start"),
                curve,
            });
        }
        Ok(Ok((sides, dropped)))
    }

    /// Loop `l`'s region.
    #[cfg(test)]
    pub(crate) fn planar_loop_region(&self, l: LoopKey, normal: Vec3<T>) -> Region<'_, T> {
        let region = self
            .loop_sides(l)
            .and_then(|(sides, dropped)| Region::of(sides, dropped, normal));
        let Ok(region) = region else {
            unreachable!("a test's loop has a reading for each edge")
        };
        region
    }

    /// The run `h1 → h2`'s [`turn::Region::measure`], closed by `closing`.
    #[cfg(test)]
    pub(crate) fn planar_run_measure(
        &self,
        run: (HalfEdgeKey, HalfEdgeKey),
        closing: RunClosing<'_, T>,
        normal: Vec3<T>,
    ) -> Option<(T, T)> {
        let Ok(Ok((sides, dropped))) = self.run_sides(run, closing) else {
            unreachable!("a test's run reaches its end")
        };
        Region::of(sides, dropped, normal).ok()?.measure()
    }

    /// Which way one closed curve, run with its parameter, turns about
    /// `normal`: the cycle of the one edge a fate cut will mint along it
    /// (`boolean::fate::circular`), by [`Body::planar_loop_winding`]'s
    /// reading.
    pub(crate) fn closed_curve_winding(
        (carrier, params): (&Curve3<T>, (T, T)),
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> LoopWinding {
        let start = carrier.eval(params.0);
        let side = Side {
            name: LoopTurnEdge::Closing,
            from: start,
            to: start,
            curve: Some(Carried::run(((carrier, params), true))),
        };
        Self::winding_of(Ok((vec![side], 0)), normal, band)
    }

    /// The reading of what is left of a loop.
    fn winding_of(
        sides: Result<Sides<'_, T>, Unwound>,
        normal: Vec3<T>,
        band: geom_core::Band,
    ) -> LoopWinding {
        let (sides, dropped) = match sides {
            Ok(sides) => sides,
            Err(why) => return LoopWinding::Unsupported(why),
        };
        if sides.is_empty() {
            return LoopWinding::EnclosesNothing;
        }
        if sides.iter().any(Side::is_enclosed)
            && let Some(crate::lane_seal::BaseTurn(read)) = T::turn_at_base(
                crate::lane_seal::Token(()),
                crate::lane_seal::BaseLoop(&sides, dropped, normal),
                band,
            )
        {
            return read;
        }
        match Region::of(sides, dropped, normal) {
            Ok(region) => LoopWinding::Wound(region.turn(band)),
            Err(why) => LoopWinding::Unsupported(why),
        }
    }

    /// [`Self::winding_of`] of a loop of a scalar over this one, on the
    /// values it holds ([`AtRestPolicy::turn_at_base`]).
    ///
    /// [`AtRestPolicy::turn_at_base`]: crate::props::AtRestPolicy::turn_at_base
    pub(crate) fn winding_of_values<S: Real<Value = T>>(
        crate::lane_seal::BaseLoop(sides, dropped, normal): crate::lane_seal::BaseLoop<'_, S>,
        band: geom_core::Band,
    ) -> LoopWinding {
        let carriers: Vec<_> = sides
            .iter()
            .map(|side| {
                side.curve.map(|((carrier, _), _)| {
                    let Carried::Curve(carrier) = carrier else {
                        unreachable!("an unrolled wall is not read through this door")
                    };
                    carrier.value_view()
                })
            })
            .collect();
        let sides = sides
            .iter()
            .zip(&carriers)
            .map(|(side, carrier)| Side {
                name: side.name,
                from: side.from.map(S::without_tangent),
                to: side.to.map(S::without_tangent),
                curve: side.curve.zip(carrier.as_ref()).map(
                    |(((_, (t0, t1)), forward), carrier)| {
                        let span = (t0.without_tangent(), t1.without_tangent());
                        ((Carried::Curve(&**carrier), span), forward)
                    },
                ),
            })
            .collect();
        Self::winding_of(Ok((sides, dropped)), normal.map(S::without_tangent), band)
    }

    /// The vertex half-edge `he` ends at: its successor's start.
    #[track_caller]
    fn half_end(&self, he: HalfEdgeKey) -> crate::entity::VertexKey {
        let next = crate::live::proven(&self.half_edges, he, EntityId::HalfEdge).next;
        linked(
            &self.half_edges,
            next,
            EntityId::HalfEdge,
            EntityId::HalfEdge(he),
            "next",
        )
        .start
    }

    /// The halves of the run `h1 → h2` in `next` order. `None` when the
    /// walk comes back to `h1` first.
    ///
    /// # Panics
    ///
    /// Where a link does not resolve, or the walk does not come back to
    /// `h1` within the arena's length (D2 row 4).
    #[track_caller]
    fn run_halves(&self, (h1, h2): (HalfEdgeKey, HalfEdgeKey)) -> Option<Vec<HalfEdgeKey>> {
        let cap = self.half_edges.len();
        let mut walk = vec![h1];
        let mut he = h1;
        while he != h2 {
            let next = crate::live::proven(&self.half_edges, he, EntityId::HalfEdge).next;
            linked(
                &self.half_edges,
                next,
                EntityId::HalfEdge,
                EntityId::HalfEdge(he),
                "next",
            );
            if next == h1 {
                return None;
            }
            assert!(
                walk.len() < cap,
                "the next walk from {} does not come back to it within the arena's length: {}",
                EntityId::HalfEdge(h1),
                crate::body::WALKS_CLOSE
            );
            walk.push(next);
            he = next;
        }
        Some(walk)
    }

    /// **What is left of the walk `halves`** (module docs): each edge it
    /// runs once, as it runs it, and how many it runs both ways.
    ///
    /// # Errors
    ///
    /// [`Unwound::Undescribed`] where it holds a self-loop whose curve has
    /// not arrived.
    fn sides_of(&self, halves: &[HalfEdgeKey]) -> Result<Sides<'_, T>, Unwound> {
        let edge_of =
            |he: HalfEdgeKey| crate::live::proven(&self.half_edges, he, EntityId::HalfEdge).edge;
        let mut runs = std::collections::BTreeMap::<_, usize>::new();
        for &he in halves {
            *runs.entry(edge_of(he)).or_default() += 1;
        }
        let mut sides = Vec::with_capacity(halves.len());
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
            let end = self.half_end(he);
            let point_of = |v| crate::live::proven(&self.vertices, v, EntityId::Vertex).point;
            // A gap is its chord, so that the sides left are always closed
            // curves.
            match edge.curve().extent(|| point_of(hd.start) == point_of(end)) {
                EdgeExtent::Undescribed => return Err(Unwound::Undescribed),
                EdgeExtent::Placeholder => continue,
                EdgeExtent::Extent => {}
            }
            if runs[&hd.edge] > 1 {
                continue;
            }
            let curve = edge.certified();
            sides.push(Side {
                name: LoopTurnEdge::Edge(hd.edge),
                from: self.linked_vertex_point(hd.start, EntityId::HalfEdge(he), "start"),
                to: self.linked_vertex_point(end, EntityId::HalfEdge(he), "end"),
                curve: curve.map(|c| Carried::run(((c.carrier(), c.params()), claim.plus))),
            });
        }
        Ok((sides, runs.values().filter(|&&n| n > 1).count()))
    }
}

/// **A chart's winding read off enclosures refined to a decision**: the
/// margin `margin` reads at each of the caller's `rungs` in turn, coarse
/// to fine, decided as `LoopWindingRead::RingRun` at the first that decides a
/// side (**`LoopWindingRead::EnclosureRefine`**: the same margin, read
/// where a finer enclosure may yet decide it), else at the finest, where
/// a margin in band is `Zero` and an undecided one escalates. A rung at
/// which `margin` reads nothing is passed over; at the finest its error
/// is the answer. A chart's margin is a lower bound on a width that a
/// finer tiling raises, so a coarse rung's `Zero` settles nothing. Read
/// by `crate::spline_trim::chart_side`, whose rungs are its curved
/// pieces' halvings and its window's tile depths.
pub(crate) fn winding_refined<R: Copy, E>(
    rungs: &[R],
    mut margin: impl FnMut(R) -> Result<Margin<geom_core::Interval>, E>,
    band: geom_core::Band,
) -> Result<Result<Decided, Indeterminate>, E> {
    let Some((&finest, coarser)) = rungs.split_last() else {
        unreachable!("every caller's rungs are a non-empty constant")
    };
    for &rung in coarser {
        let Ok(read) = margin(rung) else {
            continue;
        };
        if crate::validate::decide(LoopWindingRead::EnclosureRefine, read, band)
            .is_ok_and(|sign| sign != geom_core::Sign::Zero)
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

/// The winding of the steps' chain, each a start and the curve that
/// leaves it (`None` for a chord), to `end`, and back to the first start
/// by a chord where `closes`.
#[cfg(test)]
fn wind_steps<T: crate::props::AtRestPolicy>(
    steps: &[(geom_core::Point3<T>, Option<Traversed<'_, T>>)],
    end: geom_core::Point3<T>,
    closes: bool,
    normal: Vec3<T>,
    band: geom_core::Band,
) -> LoopWinding {
    Body::winding_of(Ok((step_sides(steps, end, closes), 0)), normal, band)
}

/// [`wind_steps`]' sides.
#[cfg(test)]
fn step_sides<'a, T: geom_core::SpanLocate>(
    steps: &[(geom_core::Point3<T>, Option<Traversed<'a, T>>)],
    end: geom_core::Point3<T>,
    closes: bool,
) -> Vec<Side<'a, T>> {
    let ends = steps.iter().skip(1).map(|s| s.0).chain([end]);
    let side = |from, to, curve: Option<Traversed<'a, T>>| Side {
        name: LoopTurnEdge::Closing,
        from,
        to,
        curve: curve.map(Carried::run),
    };
    let mut sides: Vec<_> = steps
        .iter()
        .zip(ends)
        .map(|(&(from, curve), to)| side(from, to, curve))
        .collect();
    if closes {
        sides.push(side(end, steps[0].0, None));
    }
    sides
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spiric_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_rows;
#[cfg(test)]
pub(crate) use spline_rows::quarter as quarter_arc;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod turn_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod wall_rows;
