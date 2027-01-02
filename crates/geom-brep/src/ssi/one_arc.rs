//! **Limb 3's one-arc proof**: a tube's chain holds one arc of the locus,
//! spanning the carrier, and nothing else (C2), but at an end that is a
//! node (C2's node end): the chain's box there is the node's own, whose
//! claim is the node's reading, and the node's other arcs meet the arc in
//! it. The proof is the same at every door, a search's and an edge's at
//! rest.
//!
//! Limb 3's enclosure, zero-free over a box, makes the solution set in
//! the box a graph over the slices transverse to the carrier: at most one
//! solution on each. That is less than one arc. A second arc beside the
//! first along the carrier, leaving through the box's sides, is a graph
//! too, and so is a carrier joining two arcs across a gap within ε of
//! both surfaces. This module proves the rest.
//!
//! **One piece per box.** Let `R` be a box cut to the region it is
//! searched over (the wall's knot rectangle; the region ball's cube in ℝ³ where a search
//! clips to one); it is convex. Each connected piece of the solution set
//! in `R` is a graph over the slices, so it ends on `∂R` at two distinct
//! points. It cannot end inside `R`, where the zero set continues by the
//! implicit function theorem, and it cannot close up. A boundary holding
//! exactly two solutions, each a simple crossing of `∂R`, therefore holds
//! the ends of exactly one piece. A simple crossing is counted at most
//! once, and each place on `∂R` it may fall has a read that counts it:
//! inside a face or a side, on an ℝ³ box's edge or corner, at a chart
//! window's corner, or on a cut of the walk's own. Where no read settles
//! it the walk refuses rather than miscounts; on an ℝ³ box that is
//! chiefly a crossing a hair off an edge or corner it does not cross,
//! nearer to it than the last depth's pieces part them. A tangential
//! touch of `∂R` is never counted as a crossing. On a window's side it
//! fails the monotone test; at a window's corner, whose outer signs then
//! agree, the joint rule refuses it; on an ℝ³ box's face, edge or corner
//! Krawczyk cannot isolate it, on a face or on the fold across the edge
//! or corner ([`fold`]).
//!
//! **The side arm.** Along a side of the wall's domain that lies on the
//! partner within ε no boundary zero is simple, and no count is read.
//! Where the carrier runs along such a side, its image within ε of it all
//! through a box ([`runs_along`]), the side is the edge: the box holds the
//! side's piece where the boundary pass, reading that stretch of the side
//! as it reads a whole side, finds `|φ| ≤ ε` along it, decided Zero
//! whatever its sign (D4), the wall's slope across the side is one-signed
//! all through the box, and the strip between the side and every solution
//! in the box ends within the wall whose slope was read; where the box is
//! too shallow to hold it, the wall beside it is read deeper
//! ([`side_stretch`]). Each such solution is joined to the side
//! through wall no farther from the partner than the side is, so it is no
//! second piece, however far along the wall it stands. The piece is that
//! stretch of the side, as a region of the locus, not a curve. Where the
//! partner crosses the stretch at two points decided more than ε apart,
//! one arc leaves the wall there and another enters, and the region says
//! nothing of which the carrier follows: a chain that comes to such a
//! stretch, or leaves it, and holds both crossings on its own part of it is
//! refused ([`Shortfall::JoinsArms`]). Two
//! stretches of one side link where their overlap reads within ε. A
//! carrier near a side that it does not run along is an arc's or none:
//! nothing ties two arcs it joins to each other.
//!
//! **One arc, spanning the carrier.** Consecutive boxes whose pieces
//! share a solution hold one connected arc between them, and every
//! solution in the chain lies on it. The first box's piece meets the
//! slice through the carrier's start and the last box's the slice
//! through its end, so the arc runs from end to end of the carrier: a
//! carrier overrunning its arc refuses. An arc's end counts also where a
//! zero of the locus is certified within ε of the carrier's end, between
//! two points of the wall about it where `φ` has opposite signs; a
//! side's where the end, moved across onto the side, lands on its
//! stretch at a point the boundary pass reads within ε of the plane.
//! [`Shortfall::Short`] is read for an arc where every point tried about
//! the end is certified and no sign change between two of them is within
//! ε of it. The points are the farthest along `φ`'s steepest line and
//! along a side, to first order, so an arc that touches a side within ε
//! of the end and comes no nearer reads `Short` with a solution there:
//! it names the refusal, and proves nothing of the solutions. A side's
//! end off its stretch is `Short` too, and a reading that resolves
//! neither is [`Shortfall::EndUndecided`]. A side's end whose `|φ|` is not certified
//! within ε is such a reading. Where a box resolves no piece but an end
//! is certified unreached by its own box (by the side's reading where a
//! side holds that box's piece, by an arc's where none does), no chain
//! reaches that end, and the refusal is `Short`.
//!
//! **The walks.**
//! - Chart edges ([`boundary_zeros`]): each edge is cut into runs, each
//!   of one certified sign or monotone along the edge.
//! - ℝ³ faces ([`face_roots`]): each face is cut into pieces, each
//!   isolated by the Krawczyk operator of the pair restricted to it; a
//!   piece against an edge or corner of the box, by the operator on the
//!   boundary folded across it ([`fold`]), whose box reaches past the
//!   piece and holds a solution on the edge or corner strictly inside,
//!   at a cut along the edge too; a piece at the last depth, once more
//!   grown across its cuts, which holds a solution on a cut strictly
//!   inside the face. A solution two regions isolate is counted once,
//!   or the walk refuses ([`distinct`]).
//!
//! Both cut at [`EXIT_CUT`] and stop at [`EXIT_DEPTH`] cuts or
//! [`EXIT_PIECES`] pieces. A walk that stops there proves nothing, and
//! says so ([`Shortfall::Undecided`]). The two-chart tube's walk in ℝ⁴
//! ([`super::four`]) renames that refusal where the carrier's shape
//! accounts for it ([`Shortfall::AlongSide`], [`Shortfall::EndOnSides`]);
//! these walks never do, since past the side arm an undecided reading may
//! be the arm's own, which is indeterminate.

use geom::{NurbsCurve2, Surface};
use geom_core::interval::{certified_hi, certified_lo, middle_of};
use geom_core::{Band, Bounds, CertifiedBounds, Ends, Interval, Point2, SpanLocate as _, Vec3};

use super::ChartAxis;
use super::boundary::{
    ChartEnd, ChartSide, Reading, SIDES, along, cut_along, read_stretch_by, side_stretch,
};
use super::certify::ChartWindow;
use super::enclose::{
    Box3, ChartPhi, FormOver, JetOrder, NurbsBoxes, UvWindow, implicit_enclosure,
    implicit_gradient_enclosure, refused_box,
};
use super::exhaust::UvRect;
use super::section::{SectionReader, magnitude, sign};
use geom_core::bisect::{Budget, Step, bisect_breadth_within, bisect_within};

mod fold;

/// The deepest a walk cuts one edge or face piece.
///
/// A walk that spends it leaves its rung undecided, and the tube's next
/// rung or layout is the one a branch then stores.
// work-bound: construction — the tube's next rung or layout is the one that a branch stores
pub(crate) const EXIT_DEPTH: usize = 40;

/// Where a walk cuts a piece, as a fraction of it from its low end. The
/// value is a choice, not a derivation: off the middle, where the
/// cover's own halvings put the coordinates a fixture or a pose most
/// often makes exact. A solution on a cut lies on both pieces' sides,
/// which neither isolates; a chart walk reads it at the joint of two
/// runs, and the ℝ³ walk over a piece grown across the cut, or on an
/// edge of its box on the fold reaching past the piece. The ℝ⁴ walk
/// ([`super::four`]) reads it on neither piece, and stops.
pub(crate) const EXIT_CUT: f64 = 0.5 - 1.0 / 128.0;

/// **The pieces one box's one-arc proof may read**, across all of its
/// edge or face walks, in either lane (ℝ³ here, ℝ⁴ in [`super::four`]):
/// one wall they share. It is not [`geom_core::bisect::PIECE_BUDGET`],
/// which bounds one walk; the two share a size by choice, not by
/// derivation.
///
/// Spent, it picks the next rung or layout, as [`EXIT_DEPTH`] does.
// work-bound: construction — as `EXIT_DEPTH`: the tube's next rung or layout
pub(crate) const EXIT_PIECES: Budget = Budget::new(4096);

/// Why a chain was not proved one arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shortfall {
    /// A box's boundary holds this many simple solutions, certified,
    /// other than two.
    Count(u32),
    /// Two consecutive boxes each hold one piece, but the reading that
    /// would show the pieces meet certifies no shared solution there.
    Unlinked,
    /// The chain's pieces do not reach an end of the carrier: the slice
    /// through that end is certified to hold no solution, and the
    /// carrier's end lies farther than ε from the locus.
    Short,
    /// A walk resolved no count, or a linking or end reading no sign.
    Undecided,
    /// The chain comes to a side's stretch or leaves it, and the partner
    /// crosses the chain's part of the stretch at two points decided apart
    /// ([`joins_two_arms`]): it is within ε of the locus and joins two arcs.
    JoinsArms,
    /// [`Self::Undecided`] from the reading of whether a chart chain's
    /// piece reaches the carrier's `end` (`0` its start), every box and
    /// link of the chain proved: no solution is certified on the slice
    /// through that end or within ε of it, nor certified absent.
    EndUndecided(u32),
    /// [`Self::Undecided`] from the two-chart tube's walk, renamed where
    /// the carrier's image on chart `k` (`0` the first, `1` the second)
    /// lies along a side of its domain within the end box
    /// ([`super::four::along_side`]): the locus may run on a face of
    /// every box rather than cross it, where no root is isolated.
    AlongSide(u32),
    /// [`Self::Undecided`] from the two-chart tube's walk at an end,
    /// renamed where that end lies on this many sides of the charts'
    /// domains at once, each within the end box: its root may sit on
    /// their shared edge or corner, which no face's walk isolates.
    EndOnSides(u32),
    /// The chain ends at a node, a cone's apex on the partner or a
    /// crossing tangency, whose reading claims no cube about the
    /// carrier's end there (`super::certify`'s `cube_ends`): at the
    /// chain's `end` (`0` its start), no cube up to `half` across half.
    NodeUnclaimed {
        /// Which end of the chain.
        end: u32,
        /// The widest cube's half-width, in metres.
        half: f64,
        /// The node the end is at.
        node: super::certify::CubeNode,
    },
}

/// A chart chain not proved one arc ([`one_arc`]): why, and the window
/// whose own piece did not read, where that is why. That window's reading
/// is its own, so no chain that holds it is proved one arc.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NotOneArc {
    pub(crate) shortfall: Shortfall,
    pub(crate) window: Option<ChartWindow>,
}

impl From<Shortfall> for NotOneArc {
    fn from(shortfall: Shortfall) -> Self {
        Self {
            shortfall,
            window: None,
        }
    }
}

/// The point interval at `x`.
fn pt(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// The partner's `φ` over a parameter rectangle ([`ChartPhi::over`]).
fn phi_over<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    (u0, u1, v0, v1): (f64, f64, f64, f64),
) -> Interval {
    partner.over(boxes, UvWindow::new(u0, u1, v0, v1))
}

/// The intersection of two rectangles, `None` when it has no interior.
pub(crate) fn meet(a: UvRect, b: UvRect) -> Option<UvRect> {
    let u = (a.u.0.max(b.u.0), a.u.1.min(b.u.1));
    let v = (a.v.0.max(b.v.0), a.v.1.min(b.v.1));
    (u.0 < u.1 && v.0 < v.1).then_some(UvRect { u, v })
}

/// One resolved piece of a box's boundary, in walk order.
#[derive(Clone, Copy, Debug)]
enum Run {
    /// `φ` zero-free over the piece, of this sign.
    Constant(bool),
    /// `φ` monotone along the piece, so at most one zero on it, with the
    /// certified signs of its two ends where they have one.
    Monotone(Option<bool>, Option<bool>),
}

impl Run {
    /// The signs at the run's two ends, in walk order.
    fn ends(self) -> (Option<bool>, Option<bool>) {
        match self {
            Self::Constant(s) => (Some(s), Some(s)),
            Self::Monotone(a, b) => (a, b),
        }
    }

    /// The run walked the other way.
    fn reversed(self) -> Self {
        match self {
            Self::Constant(s) => Self::Constant(s),
            Self::Monotone(a, b) => Self::Monotone(b, a),
        }
    }
}

/// One edge of a box's boundary resolved into [`Run`]s, in the order of
/// its running coordinate.
///
/// Each piece is cut until one of two things holds:
/// - `φ` is zero-free over it. That is read by the mean-value form about
///   the piece's middle, which keeps the cancellation of `n·S` along the
///   piece that a box of `S` per coordinate loses, or else by that box.
/// - Its derivative along the edge is zero-free.
///
/// `None` when a piece resolves neither way within [`EXIT_DEPTH`] cuts,
/// or `pieces` passes [`EXIT_PIECES`].
fn edge_runs<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    (along_u, c, (a, b)): (bool, f64, (f64, f64)),
    pieces: &mut Budget,
) -> Option<Vec<Run>> {
    let partner = partner.into();
    let piece = |s: f64, t: f64| if along_u { (s, t, c, c) } else { (c, c, s, t) };
    let sign_at = |s: f64| sign(phi_over(boxes, partner, piece(s, s)));
    let mut out = Vec::new();
    let walked = bisect_within([(a, b, 0)], pieces, |(s, t, depth)| {
        let (r0, r1, r2, r3) = piece(s, t);
        let slope = partner.partial(boxes, UvWindow::new(r0, r1, r2, r3), along_u);
        // `[m − h, m + h]` holds `[s, t]`: `h` is the larger half,
        // rounded up.
        let m = geom::mid_param(s, t);
        let h = (m - s).max(t - m).next_up();
        let mean = phi_over(boxes, partner, piece(m, m)) + slope * Interval::from_bounds(-h, h);
        let whole = || {
            let (u0, u1, v0, v1) = piece(s, t);
            sign(partner.over_unless(boxes, UvWindow::new(u0, u1, v0, v1), |f| sign(f).is_some()))
        };
        if let Some(s) = sign(mean).or_else(whole) {
            out.push(Run::Constant(s));
            return Step::Settled;
        }
        if sign(slope).is_some() {
            out.push(Run::Monotone(sign_at(s), sign_at(t)));
            return Step::Settled;
        }
        if depth >= EXIT_DEPTH {
            return Step::Stop(());
        }
        let cut = s + EXIT_CUT * (t - s);
        // The low half first, so `out` runs in the edge's order.
        Step::Halve([(s, cut, depth + 1), (cut, t, depth + 1)])
    });
    if !matches!(walked, Ok(None)) {
        return None;
    }
    Some(out)
}

/// How many zeros `φ` has on the boundary of `rect`, each certified a
/// simple crossing, walked once around as [`Run`]s.
///
/// - Between two points of certified sign, one run holds one zero where
///   the signs differ and none where they agree.
/// - Two monotone runs meeting at a point of no certified sign (a zero on
///   a cut or a corner) hold exactly one zero where the outer signs
///   differ.
/// - Outer signs that agree around such a point could hold none or two:
///   a touch at a corner, which is no crossing. That is `None`, as are
///   two such points in a row, and an edge [`edge_runs`] does not
///   resolve.
pub(crate) fn boundary_zeros<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    rect: UvRect,
) -> Option<u32> {
    let partner = partner.into();
    let ((u0, u1), (v0, v1)) = (rect.u, rect.v);
    let mut pieces = EXIT_PIECES;
    // Counter-clockwise: the top and left edges are walked backwards.
    let mut runs = Vec::new();
    for (edge, back) in [
        ((true, v0, (u0, u1)), false),
        ((false, u1, (v0, v1)), false),
        ((true, v1, (u0, u1)), true),
        ((false, u0, (v0, v1)), true),
    ] {
        let mut r = edge_runs(boxes, partner, edge, &mut pieces)?;
        if back {
            r = r.into_iter().rev().map(Run::reversed).collect();
        }
        runs.extend(r);
    }
    // The sign at each joint (after run `j`): either neighbour's word.
    let k = runs.len();
    let joints: Vec<Option<bool>> = (0..k)
        .map(|j| runs[j].ends().1.or(runs[(j + 1) % k].ends().0))
        .collect();
    let start = joints.iter().position(Option::is_some)?;
    let mut zeros = 0u32;
    let mut from = joints[start]?;
    let mut unknown = 0u32;
    for step in 1..=k {
        let j = (start + step) % k;
        let Some(to) = joints[j] else {
            unknown += 1;
            if unknown > 1 {
                return None;
            }
            continue;
        };
        match (unknown, from == to) {
            (_, false) => zeros += 1,
            (0, true) => {}
            (_, true) => return None,
        }
        from = to;
        unknown = 0;
    }
    Some(zeros)
}

/// The ends of the line through `p` along `e`, cut to `rect`, each
/// clamped into it, so the segment between them lies in `rect`
/// (convex). `None` where the line misses the interior of `rect`.
fn slice(p: (f64, f64), e: (f64, f64), rect: UvRect) -> Option<[(f64, f64); 2]> {
    slice_within(p, e, rect, (f64::NEG_INFINITY, f64::INFINITY))
}

/// [`slice`](fn@slice) of the points `p + t·e` alone with `t` between
/// `lo` and `hi`.
fn slice_within(
    p: (f64, f64),
    e: (f64, f64),
    rect: UvRect,
    (mut lo, mut hi): (f64, f64),
) -> Option<[(f64, f64); 2]> {
    for (pc, ec, (r0, r1)) in [(p.0, e.0, rect.u), (p.1, e.1, rect.v)] {
        if ec == 0.0 {
            if !(r0..=r1).contains(&pc) {
                return None;
            }
            continue;
        }
        let (a, b) = ((r0 - pc) / ec, (r1 - pc) / ec);
        lo = lo.max(a.min(b));
        hi = hi.min(a.max(b));
    }
    if lo.partial_cmp(&hi) != Some(core::cmp::Ordering::Less) {
        return None;
    }
    let at = |t: f64| {
        (
            (p.0 + t * e.0).clamp(rect.u.0, rect.u.1),
            (p.1 + t * e.1).clamp(rect.v.0, rect.v.1),
        )
    };
    Some([at(lo), at(hi)])
}

/// The certified sign of `φ` at a chart point; `None`, no sign, where the
/// reading holds zero or does not certify.
fn sign_at<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    (u, v): (f64, f64),
) -> Option<bool> {
    sign(phi_over(boxes, partner, (u, u, v, v)))
}

/// Whether `φ` changes sign between the two ends of the line through
/// `p` along `e`, cut to `rect` ([`slice`](fn@slice)). `Some(true)` puts a zero on
/// the segment between them, which lies in `rect`. `Some(false)`: both
/// ends are certified of one sign. `None`: an end has no certified
/// sign, or the line misses the interior of `rect`.
pub(crate) fn holds_zero<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    p: (f64, f64),
    e: (f64, f64),
    rect: UvRect,
) -> Option<bool> {
    let [a, b] = slice(p, e, rect)?;
    Some(sign_at(boxes, partner, a)? != sign_at(boxes, partner, b)?)
}

/// What one window, cut to the wall's domain, holds: exactly one piece
/// of the locus, of one of two kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    /// Two simple solutions on its boundary ([`boundary_zeros`]): the
    /// ends of one arc.
    Crossing,
    /// The stretch of its boundary on this side of the wall's domain, which
    /// the carrier runs along in the window ([`runs_along`]): the boundary
    /// pass reads it within ε of the partner, and every solution in the
    /// window is joined to it ([`side_stretch`]).
    Side(ChartSide),
    /// A node's box at an end of the chain (C2's node end), whose claim
    /// is the node's own reading, read before the chain is
    /// ([`super::node::node_box`]): the part of the box on the wall holds
    /// no critical point of `φ` but a node within ε of the
    /// carrier's end, and the box is at most
    /// [`super::certify::NODE_BOX_REACH`]² of the node's settle reach
    /// across. What it waives there is bounded by that box: the
    /// transverse enclosure and the count of the piece in it are not
    /// read, the node's four arcs meeting in it.
    Node,
}

/// The coordinate `side` fixes, of `r`'s edge on that side.
pub(super) fn edge_at(side: ChartSide, r: UvRect) -> f64 {
    let (lo, hi) = match side.fixed {
        ChartAxis::U => r.u,
        ChartAxis::V => r.v,
    };
    if side.end == ChartEnd::Low { lo } else { hi }
}

/// The coordinate `side` fixes, of a chart point, and the one along it.
fn split((u, v): (f64, f64), side: ChartSide) -> (f64, f64) {
    match side.fixed {
        ChartAxis::U => (u, v),
        ChartAxis::V => (v, u),
    }
}

/// Whether `r` has an edge on `side` of `domain`.
fn on_side(r: UvRect, domain: UvRect, side: ChartSide) -> bool {
    edge_at(side, r) == edge_at(side, domain)
}

/// The reader of `φ` along each side of the wall's domain, in [`SIDES`]
/// order: the boundary pass's row of the net for that side
/// ([`super::boundary::side_row`]), its control points enclosed
/// ([`SectionReader::implicit_enclosed`]): the row's composite with the
/// partner's form, the boundary pass's arithmetic. `None` where the
/// composite is refused, and that side holds no piece.
pub(crate) fn side_readers<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
) -> [Option<SectionReader>; 4] {
    let partner = partner.into();
    SIDES.map(|side| {
        let (knots, row, weights) = super::boundary::side_row_parts(boxes.surface(), side);
        let control: Vec<[Interval; 3]> = row
            .iter()
            .map(|c| [c.x, c.y, c.z].map(Interval::from_certified))
            .collect();
        SectionReader::implicit_enclosed(&knots, &control, &weights, partner.0)
    })
}

/// The reader of `side`, from [`side_readers`].
fn reader_of(readers: &[Option<SectionReader>; 4], side: ChartSide) -> Option<&SectionReader> {
    SIDES
        .iter()
        .zip(readers)
        .find_map(|(s, r)| (*s == side).then_some(r.as_ref()).flatten())
}

/// **Whether the carrier runs along `side` in a window**: its image there,
/// held by `hull`, lies within ε of the side, in metres on the wall. The
/// wall's speed across is read over `r`, the window cut to the wall's
/// domain, which holds the image and the way across from it to the side.
fn runs_along<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    (side, domain): (ChartSide, UvRect),
    (r, hull): (UvRect, UvRect),
    eps: f64,
) -> bool {
    let (lo, hi) = match side.fixed {
        ChartAxis::U => hull.u,
        ChartAxis::V => hull.v,
    };
    let at = pt(edge_at(side, domain));
    let off = magnitude(Interval::from_bounds(lo, hi) - at);
    r.window().is_some_and(|w| {
        let speed = boxes.speed_sup(w, side.fixed == ChartAxis::U);
        magnitude(pt(off) * pt(speed)) <= eps
    })
}

/// The side a window's piece lies along: one of its edges on a side of
/// the domain, which the carrier runs along in the window
/// ([`runs_along`]), and whose stretch there is the one piece
/// ([`side_stretch`]); `None` where none does.
fn side_piece<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    (domain, readers): (UvRect, &[Option<SectionReader>; 4]),
    (r, hull): (UvRect, UvRect),
    band: Band,
) -> Option<ChartSide> {
    let partner = partner.into();
    let across = |w: Option<UvWindow>, along_u| partner.partial(boxes, w, along_u);
    SIDES.into_iter().find(|&side| {
        on_side(r, domain, side)
            && runs_along(boxes, (side, domain), (r, hull), band.zero())
            && reader_of(readers, side)
                .is_some_and(|reader| side_stretch(&across, reader, (side, domain), r, band.zero()))
    })
}

/// The one piece a window holds, cut to the wall's domain (`r`) and
/// holding the carrier's image `hull`: a side the carrier runs along, or
/// else its boundary's two simple zeros. The side is read first: along one
/// within ε of the partner no zero on it is simple, and the walk spends
/// its pieces finding that out.
///
/// # Errors
///
/// [`Shortfall::Count`] for a count other than two with no side's piece,
/// [`Shortfall::Undecided`] for a walk that resolved none.
fn piece<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    sides: (UvRect, &[Option<SectionReader>; 4]),
    (r, hull): (UvRect, UvRect),
    band: Band,
) -> Result<Piece, Shortfall> {
    let partner = partner.into();
    if let Some(side) = side_piece(boxes, partner, sides, (r, hull), band) {
        return Ok(Piece::Side(side));
    }
    match boundary_zeros(boxes, partner, r) {
        Some(2) => Ok(Piece::Crossing),
        Some(n) => Err(Shortfall::Count(n)),
        None => Err(Shortfall::Undecided),
    }
}

/// Whether the window `w` of a chart chain, no node's box, reads no
/// one piece ([`piece`]): no chain that holds it is proved one arc
/// ([`one_arc`]).
pub(crate) fn refuses_window<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    w: &ChartWindow,
    band: Band,
) -> bool {
    let (partner, domain) = (partner.into(), boxes.domain());
    let readers = side_readers(boxes, partner);
    meet(w.rect, domain)
        .is_none_or(|r| piece(boxes, partner, (domain, &readers), (r, w.hull), band).is_err())
}

/// A reading that should certify a solution.
fn found(reading: Option<bool>, missing: Shortfall) -> Result<(), Shortfall> {
    match reading {
        Some(true) => Ok(()),
        Some(false) => Err(missing),
        None => Err(Shortfall::Undecided),
    }
}

/// The Euclidean norm of a vector of three non-negative bounds, as an
/// enclosure.
fn norm3(c: [f64; 3]) -> Interval {
    use geom_core::Real as _;
    let [x, y, z] = c.map(pt);
    (x.powi(2) + y.powi(2) + z.powi(2)).sqrt()
}

/// How far any point of `a` can lie from any point of `b`, rounded up;
/// `∞` where a side is not certified.
fn farthest(a: Box3, b: Box3) -> f64 {
    let d = |x: Interval, y: Interval| {
        let (x, y) = (x.ends()?, y.ends()?);
        Some((x.hi() - y.lo()).max(y.hi() - x.lo()).next_up())
    };
    let reach = || norm3([d(a.x, b.x)?, d(a.y, b.y)?, d(a.z, b.z)?]).ends();
    reach().map_or(f64::INFINITY, Ends::hi)
}

/// How near any point of `a` can lie to any point of `b`, rounded down;
/// `0` where a side is not certified.
fn nearest(a: Box3, b: Box3) -> f64 {
    let g = |x: Interval, y: Interval| {
        let (x, y) = (x.ends()?, y.ends()?);
        Some((x.lo() - y.hi()).max(y.lo() - x.hi()).next_down().max(0.0))
    };
    let gap = || norm3([g(a.x, b.x)?, g(a.y, b.y)?, g(a.z, b.z)?]).ends();
    gap().map_or(0.0, Ends::lo)
}

/// What a reading of the solutions near a carrier's end found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Near {
    /// A solution within ε of the end, certified.
    Found,
    /// No sign change, certified: the reading's chord has none between its
    /// ends, or the part of it that does lies wholly farther than ε from
    /// the end. A solution where `φ` keeps its sign (a touch) is not
    /// excluded, so this names a refusal and proves nothing.
    Far,
    /// The reading resolved neither.
    Unknown,
}

/// Whether the chord from `a` to `b` holds a solution within `eps` metres
/// of `end`: its ends take certified opposite signs, and the chord is cut
/// at [`EXIT_CUT`], keeping the sign change, until the wall over the part
/// kept lies within `eps` of `end` ([`Near::Found`]), or wholly farther
/// ([`Near::Far`]). About a cut with no certified sign both ends are drawn
/// in on it, so what is kept is the stretch the arithmetic does not sign
/// and no more. A chord whose wall lies wholly farther than `eps` from
/// `end`, or with both ends certified of one sign, is [`Near::Far`]; an
/// unsigned end, or an unsigned stretch reaching past `eps`, is
/// [`Near::Unknown`].
fn crossing_near<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    [a, b]: [(f64, f64); 2],
    (end, eps): (Box3, f64),
) -> Near {
    let wall = |a, b| UvWindow::spanning(a, b).map_or_else(refused_box, |w| boxes.rect_box(w));
    // The wall over the whole chord farther than `eps` from the end: no
    // solution on it is near, whatever its signs.
    if nearest(wall(a, b), end) > eps {
        return Near::Far;
    }
    let (Some(sa), Some(sb)) = (sign_at(boxes, partner, a), sign_at(boxes, partner, b)) else {
        return Near::Unknown;
    };
    if sa == sb {
        return Near::Far;
    }
    // Off the middle, as the walks cut: a chord about a carrier on the
    // locus has it at its middle.
    let cut =
        |a: (f64, f64), b: (f64, f64)| (a.0 + EXIT_CUT * (b.0 - a.0), a.1 + EXIT_CUT * (b.1 - a.1));
    let (mut lo, mut hi) = (a, b);
    // The stretch between two cuts of no certified sign, once one is met.
    let mut unsigned: Option<[(f64, f64); 2]> = None;
    for _ in 0..NEAR_HALVINGS {
        let seg = wall(lo, hi);
        if farthest(seg, end) <= eps {
            return Near::Found;
        }
        if nearest(seg, end) > eps {
            return Near::Far;
        }
        let Some([from, to]) = unsigned else {
            let mid = cut(lo, hi);
            if mid == lo || mid == hi {
                return Near::Unknown;
            }
            match sign_at(boxes, partner, mid) {
                Some(s) if s == sa => lo = mid,
                Some(_) => hi = mid,
                None => unsigned = Some([mid, mid]),
            }
            continue;
        };
        let (l, h) = (cut(lo, from), cut(hi, to));
        let spent = (l == lo || l == from) && (h == hi || h == to);
        if spent || farthest(wall(from, to), end) > eps {
            return Near::Unknown;
        }
        match (sign_at(boxes, partner, l), sign_at(boxes, partner, h)) {
            // A sign change on one side of the stretch: it is kept.
            (Some(s), _) if s != sa => (hi, unsigned) = (l, None),
            (_, Some(s)) if s == sa => (lo, unsigned) = (h, None),
            (l_sign, h_sign) => {
                let (mut from, mut to) = (from, to);
                if l_sign.is_some() {
                    lo = l
                } else {
                    from = l
                }
                if h_sign.is_some() {
                    hi = h
                } else {
                    to = h
                }
                unsigned = Some([from, to]);
            }
        }
    }
    Near::Unknown
}

/// Whether a solution of the window `r` lies within `eps` metres of the
/// carrier's end `end`, its chart point `q`. `φ` is read where it is
/// largest and least over the part of the window within `eps` of `q`, to
/// first order in `eps`: that far either way along its steepest direction
/// on the wall, and, where a side of the window is within `eps` of `q`,
/// that far either way along it from `q` moved straight across. Where two
/// of those points take opposite signs a solution lies between them
/// ([`crossing_near`]; the window is convex), and [`Near::Far`] is read
/// where all are certified of one sign, or every such solution far.
///
/// An arc that ends on the wall's side leaves no solution across it: it is
/// read along the side, and at a corner between the two sides that meet
/// there.
///
/// Only the wall within `eps` of the end is read, which every window about
/// that end holds, so every rung reads the same.
fn near_end<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    q: (f64, f64),
    r: UvRect,
    (end, eps): (Box3, f64),
) -> Near {
    let q = (q.0.clamp(r.u.0, r.u.1), q.1.clamp(r.v.0, r.v.1));
    let Some(jet) = UvWindow::spanning(q, q).and_then(|w| boxes.jet(w, JetOrder::First)) else {
        return Near::Unknown;
    };
    // `NaN` where nothing is known of a component: then no line's reach is
    // finite below, and the end is unread.
    let mid = |v: Vec3<Interval>| v.map(middle_of);
    let p = jet.point;
    let at = Box3 {
        x: p.x,
        y: p.y,
        z: p.z,
    };
    let (su, sv) = (mid(jet.du), mid(jet.dv));
    let g = mid(partner.0.gradient(partner.0.framed(at)));
    let (gu, gv) = (g.dot(su), g.dot(sv));
    let (uu, uv, vv) = (su.dot(su), su.dot(sv), sv.dot(sv));
    let steepest = (vv * gu - uv * gv, uu * gv - uv * gu);
    let mut lines = vec![(q, steepest)];
    for (c, fixes_u) in [(r.u.0, true), (r.u.1, true), (r.v.0, false), (r.v.1, false)] {
        let (off, speed) = if fixes_u {
            ((q.0 - c).abs(), uu.sqrt())
        } else {
            ((q.1 - c).abs(), vv.sqrt())
        };
        if off * speed <= eps {
            lines.push(if fixes_u {
                ((c, q.1), (0.0, 1.0))
            } else {
                ((q.0, c), (1.0, 0.0))
            });
        }
    }
    // The points of each sign, and whether one has none.
    let (mut above, mut below, mut unsigned) = (Vec::new(), Vec::new(), false);
    for (p, d) in lines {
        let reach = eps / (su * d.0 + sv * d.1).norm();
        // The wall does not move along `d`, to first order.
        if !reach.is_finite() {
            return Near::Unknown;
        }
        // A line that leaves the window at once holds nothing past `p`.
        for x in slice_within(p, d, r, (-reach, reach)).into_iter().flatten() {
            match sign_at(boxes, partner, x) {
                Some(true) => above.push(x),
                Some(false) => below.push(x),
                None => unsigned = true,
            }
        }
    }
    let mut unread = unsigned || (above.is_empty() && below.is_empty());
    for &a in &above {
        for &b in &below {
            match crossing_near(boxes, partner, [a, b], (end, eps)) {
                Near::Found => return Near::Found,
                Near::Unknown => unread = true,
                Near::Far => {}
            }
        }
    }
    if unread { Near::Unknown } else { Near::Far }
}

/// The most cuts [`crossing_near`] takes: past this many a chord is below
/// an `f64`'s resolution.
// work-bound: unspendable — the ends are adjacent floats first
const NEAR_HALVINGS: u32 = 1100;

/// A carrier's end, as the slice through it reads it.
#[derive(Clone, Copy, Debug)]
struct CarrierEnd {
    /// The slice's direction in the chart.
    e: (f64, f64),
    /// The carrier's point there, enclosed.
    at: Box3,
}

/// **The window's piece reaches the carrier's end.**
/// - A side's piece reaches it where the end's chart point, moved
///   straight across onto the side, lands on the window's stretch, at a
///   point the boundary pass reads within ε ([`read_stretch_by`]). The
///   slice through the end is not read: at a corner of the domain it
///   leaves the window at once.
/// - An arc reaches it where the slice holds a solution in the window
///   ([`holds_zero`]), or the carrier's end lies within ε of a solution
///   in the window ([`near_end`]).
///
/// [`Shortfall::Short`] only where an arc's end reads [`Near::Far`]
/// ([`end_reading`]) or a side's end is off its stretch. A
/// reading that resolves neither is [`Shortfall::Undecided`]: an arc's
/// end read neither way, a side's end whose `φ` is refused
/// or whose `|φ|` is not certified within ε ([`Reading::Unread`], which
/// is no certificate that it is beyond).
fn reaches_end<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    (readers, eps): (&[Option<SectionReader>; 4], f64),
    (piece, r): (Piece, UvRect),
    q: (f64, f64),
    end: CarrierEnd,
) -> Result<(), Shortfall> {
    let partner = partner.into();
    match piece {
        Piece::Node => Ok(()),
        Piece::Side(side) => {
            let t = split(q, side).1;
            let (a, b) = super::boundary::along(side, r);
            if !(a <= t && t <= b) {
                return Err(Shortfall::Short);
            }
            let reader = reader_of(readers, side).ok_or(Shortfall::Undecided)?;
            match read_stretch_by(reader, (side, cut_along(side, r, (t, t))), eps) {
                Reading::Within(_) => Ok(()),
                Reading::Unread => Err(Shortfall::Undecided),
            }
        }
        Piece::Crossing => match end_reading(boxes, partner, r, q, end, eps) {
            Near::Found => Ok(()),
            Near::Far => Err(Shortfall::Short),
            Near::Unknown => Err(Shortfall::Undecided),
        },
    }
}

/// How the window `r` reads the carrier's end `q` by an arc's standard:
/// [`Near::Found`] where the slice through the end holds a solution
/// ([`holds_zero`]) or one lies within ε of the end ([`near_end`]);
/// [`Near::Far`] where the slice is certified to hold none and every
/// near reading is certified far; else [`Near::Unknown`].
fn end_reading<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    r: UvRect,
    q: (f64, f64),
    end: CarrierEnd,
    eps: f64,
) -> Near {
    match holds_zero(boxes, partner, q, end.e, r) {
        Some(true) => Near::Found,
        reading => match (near_end(boxes, partner, q, r, (end.at, eps)), reading) {
            (Near::Found, _) => Near::Found,
            (Near::Far, Some(false)) => Near::Far,
            _ => Near::Unknown,
        },
    }
}

/// Whether the window `r` reads the carrier's end `q` as [`Near::Far`]
/// ([`end_reading`]).
fn end_far<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: ChartPhi<'_>,
    r: UvRect,
    q: (f64, f64),
    end: CarrierEnd,
    eps: f64,
) -> bool {
    end_reading(boxes, partner, r, q, end, eps) == Near::Far
}

/// **Consecutive windows hold one piece between them**, read on the
/// slice through the knot `p` they share, cut to their overlap.
/// - An arc on either side: a solution there lies on it, and on the
///   other's piece (an arc's, or joined to a side's stretch, as every
///   solution of the side's window is).
/// - Two stretches of one side: they overlap along it, and the boundary
///   pass reads the overlap within ε ([`read_stretch_by`]).
/// - A stretch of a side and a node's box the side cuts: the same, the
///   box's part on the wall having an edge on the side. `φ` changes sign
///   across no slice there, the side being the arc.
fn link<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    (domain, readers, eps): (UvRect, &[Option<SectionReader>; 4], f64),
    (a, b): (Piece, Piece),
    overlap: UvRect,
    (p, e): ((f64, f64), (f64, f64)),
) -> Result<(), Shortfall> {
    let partner = partner.into();
    let along = |s: ChartSide| {
        let reader = reader_of(readers, s).ok_or(Shortfall::Undecided)?;
        match read_stretch_by(reader, (s, overlap), eps) {
            Reading::Within(_) => Ok(()),
            Reading::Unread => Err(Shortfall::Undecided),
        }
    };
    match (a, b) {
        (Piece::Side(s), Piece::Side(t)) => {
            if s != t || !on_side(overlap, domain, s) {
                return Err(Shortfall::Unlinked);
            }
            along(s)
        }
        (Piece::Side(s), Piece::Node) | (Piece::Node, Piece::Side(s))
            if on_side(overlap, domain, s) =>
        {
            along(s)
        }
        _ => found(
            holds_zero(boxes, partner, p, e, overlap),
            Shortfall::Unlinked,
        ),
    }
}

/// The pcurve's point at a parameter the walk chose in `f64` (a
/// window's end): a place. `None` off the
/// pcurve's spans.
fn pcurve_at<T: CertifiedBounds>(pcurve: &NurbsCurve2<T>, t: f64) -> Option<Point2<T>> {
    Some(pcurve.span_at(t)?.eval_in_span_at(t))
}

/// The middle of [`pcurve_at`]'s point; `NaN` off the pcurve's spans.
fn chart_point<T: CertifiedBounds>(pcurve: &NurbsCurve2<T>, t: f64) -> (f64, f64) {
    pcurve_at(pcurve, t).map_or((f64::NAN, f64::NAN), |p| (middle_of(p.x), middle_of(p.y)))
}

/// The carrier's two ends as a chart chain's `first` and `last` windows
/// read them: each one's chart point, and the end ([`CarrierEnd`]).
fn carrier_ends<T: CertifiedBounds>(
    pcurve: &NurbsCurve2<T>,
    [first, last]: [&(ChartWindow, (f64, f64)); 2],
    ends: [Box3; 2],
) -> [((f64, f64), CarrierEnd); 2] {
    let [start, end] = ends;
    [
        (
            chart_point(pcurve, first.0.ends.0),
            CarrierEnd {
                e: first.1,
                at: start,
            },
        ),
        (
            chart_point(pcurve, last.0.ends.1),
            CarrierEnd { e: last.1, at: end },
        ),
    ]
}

/// **Whether an end of the carrier refuses a chart chain with these
/// `first` and `last` windows**, whatever its other windows hold: the
/// end's window is no node's box, its piece lies along no side
/// ([`side_piece`]), and no solution of it is certified on the slice
/// through the end or within ε of it ([`end_reading`]). [`one_arc`] then
/// refuses the chain. It costs a few points of the wall where the window's
/// piece is an arc that reaches the end.
pub(crate) fn refuses_an_end<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    (domain, band): (UvRect, Band),
    pcurve: &NurbsCurve2<T>,
    windows: [&(ChartWindow, (f64, f64)); 2],
    ends: [Box3; 2],
) -> bool {
    let partner = partner.into();
    let read = carrier_ends(pcurve, windows, ends);
    windows.into_iter().zip(read).any(|((w, _), (q, end))| {
        let Some(r) = meet(w.rect, domain) else {
            return true;
        };
        !w.node
            && end_reading(boxes, partner, r, q, end, band.zero()) != Near::Found
            && side_piece(
                boxes,
                partner,
                (domain, &side_readers(boxes, partner)),
                (r, w.hull),
                band,
            )
            .is_none()
    })
}

/// The most pieces of a side [`arms_apart`] reads. What it has not signed
/// by then parts no two crossings, and the chain is read as without it.
// work-bound: cap — crossings past it are not told apart, and the side's stretch joins them
const ARMS_PIECES: usize = 512;

/// **Whether the partner crosses `side` twice or more in the stretch
/// `[a, b]`, two of the crossings decided apart**: a stretch where `φ` is
/// certified of one sign, its ends more than `eps` metres from each other,
/// with a point of the other sign certified on either side of it. Each
/// change of sign holds a crossing, so an arc of the locus leaves the wall
/// at one and another enters at the other.
///
/// `false` proves nothing: the crossings may be nearer than `eps`, which
/// is one coincidence, or not resolved.
fn arms_apart<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    reader: &SectionReader,
    (side, domain): (ChartSide, UvRect),
    (a, b): (f64, f64),
    eps: f64,
) -> bool {
    let mut signed: Vec<(f64, f64, bool)> = Vec::new();
    // Breadth first: a stretch on the partner to rounding never signs, and
    // must not spend the reads that would part the crossings beside it.
    let _what_it_signed_stands =
        bisect_breadth_within([(a, b)], &mut Budget::new(ARMS_PIECES), |(s, t)| {
            if let Some(positive) = sign(reader.over((s, t))) {
                signed.push((s, t, positive));
                return Step::Settled;
            }
            let m = geom::mid_param(s, t);
            if s < m && m < t {
                Step::Halve([(s, m), (m, t)])
            } else {
                Step::<_, ()>::Settled
            }
        });
    signed.sort_by(|p, q| p.0.total_cmp(&q.0));
    let at = |t: f64| {
        let fixed = edge_at(side, domain);
        let (u, v) = split((fixed, t), side);
        UvWindow::new(u, u, v, v).map_or_else(refused_box, |w| boxes.rect_box(w))
    };
    let runs: Vec<_> = signed.chunk_by(|p, q| p.2 == q.2).collect();
    runs.len() > 2
        && runs[1..runs.len() - 1]
            .iter()
            .any(|run| nearest(at(run[0].0), at(run[run.len() - 1].1)) > eps)
}

/// Whether a chain of `pieces` over the windows `clipped` passes along a
/// side's stretch from one arm of the locus to another ([`arms_apart`]): a
/// run of windows holding one side's stretch, over which the carrier meets
/// two crossings of the partner decided apart. A run that starts or ends the
/// chain is read from the carrier's own end `ends` on, for the side past
/// that end is no part of the chain's: an arc that starts at its crossing
/// keeps to one side of it, and a chain that ends past two has joined their
/// arms. A chain that is all one run lies along the side, which is its edge,
/// and joins nothing.
///
/// `through` is where the carrier passes from window `k - 1` to window `k`,
/// for `k` from 1.
fn joins_two_arms<T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    readers: &[Option<SectionReader>; 4],
    (domain, eps): (UvRect, f64),
    (pieces, clipped): (&[Piece], &[UvRect]),
    (ends, through): ([(f64, f64); 2], impl Fn(usize) -> (f64, f64)),
) -> bool {
    let mut from = 0;
    pieces.chunk_by(|p, q| p == q).any(|run| {
        let held = from..from + run.len();
        from = held.end;
        let (starts, stops) = (held.start == 0, held.end == pieces.len());
        let (Piece::Side(side), false) = (run[0], starts && stops) else {
            return false;
        };
        let place = |p| split(p, side).1;
        // The run's stretch, cut at the carrier's end there where it has
        // one, which lies the way the carrier leaves the run.
        let (lo, hi) = clipped[held.clone()]
            .iter()
            .map(|r| along(side, *r))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b)| {
                (lo.min(a), hi.max(b))
            });
        let cut = if starts {
            Some((place(ends[0]), place(through(held.end))))
        } else if stops {
            Some((place(ends[1]), place(through(held.start))))
        } else {
            None
        };
        let stretch = match cut {
            Some((end, on)) if end < on => (lo.max(end), hi),
            Some((end, on)) if on < end => (lo, hi.min(end)),
            _ => (lo, hi),
        };
        stretch.0 < stretch.1
            && reader_of(readers, side)
                .is_some_and(|reader| arms_apart(boxes, reader, (side, domain), stretch, eps))
    })
}

/// **The chart chain's solution set is one arc, and it spans the
/// carrier** (module docs).
///
/// - **Hypothesis:** a zero-free `∂φ/∂e⊥` over every window, each
///   clipped to the wall's `domain` as every enclosure over it is.
/// - **Each window:** it holds one piece ([`piece`]), or it is a node's
///   box at an end of the chain ([`super::certify::ChartWindow::node`]),
///   whose claim is the node's own reading and whose arc ends at the
///   node, the carrier's end.
/// - **Consecutive windows:** their pieces meet ([`link`]).
/// - **A side's stretch that the chain comes to or leaves** joins no two arms
///   ([`joins_two_arms`]).
/// - **The last window and the first:** their pieces meet too, where the
///   carrier's ends are not read apart ([`closes`]), each window holds
///   the image's other end, and neither is a node's box. Otherwise the
///   link is not asked and `Ok` says nothing of it. So it is with an
///   image that runs from side to side of its chart, and with one that
///   the caller cut at a seam, each cut's chain being read on its own.
/// - **The carrier's ends:** the first window's piece reaches the
///   carrier's start, the last window's its end ([`reaches_end`]).
///
/// # Errors
///
/// The first [`Shortfall`] met: windows in order, then links in order,
/// then the start and the end; with the window, where it is one's.
pub(crate) fn one_arc<'p, T: CertifiedBounds>(
    boxes: &NurbsBoxes<'_, T>,
    partner: impl Into<ChartPhi<'p>>,
    (domain, band): (UvRect, Band),
    pcurve: &NurbsCurve2<T>,
    windows: &[(ChartWindow, (f64, f64))],
    ends: [Box3; 2],
) -> Result<(), NotOneArc> {
    let partner = partner.into();
    let clipped = windows
        .iter()
        .map(|(w, _)| meet(w.rect, domain))
        .collect::<Option<Vec<UvRect>>>()
        .ok_or(Shortfall::Undecided)?;
    let (Some(first), Some(last)) = (windows.first(), windows.last()) else {
        return Err(Shortfall::Undecided.into());
    };
    let [start, end] = carrier_ends(pcurve, [first, last], ends);
    let carrier_ends = [(0, start.0, start.1), (windows.len() - 1, end.0, end.1)];
    let readers = side_readers(boxes, partner);
    let piece_at = |k: usize| {
        if windows[k].0.node {
            return Ok(Piece::Node);
        }
        let held = (clipped[k], windows[k].0.hull);
        piece(boxes, partner, (domain, &readers), held, band)
    };
    let pieces = (0..clipped.len())
        .map(|k| {
            piece_at(k).map_err(|shortfall| NotOneArc {
                shortfall,
                window: Some(windows[k].0),
            })
        })
        .collect::<Result<Vec<Piece>, NotOneArc>>();
    // A window that resolves no piece leaves the chain undecided, unless
    // an end of the carrier is certified unreached by its window: by the
    // side's reading where a side holds the window's piece, and by an
    // arc's where none does. No chain reaches that end, whatever the
    // undecided window holds.
    let unreached = |&(k, q, end): &(usize, (f64, f64), CarrierEnd)| match piece_at(k) {
        Ok(Piece::Node) => false,
        Ok(p @ Piece::Side(_)) => {
            reaches_end(
                boxes,
                partner,
                (&readers, band.zero()),
                (p, clipped[k]),
                q,
                end,
            ) == Err(Shortfall::Short)
        }
        _ => end_far(boxes, partner, clipped[k], q, end, band.zero()),
    };
    let pieces = match pieces {
        Err(refused)
            if refused.shortfall == Shortfall::Undecided && carrier_ends.iter().any(unreached) =>
        {
            return Err(NotOneArc {
                shortfall: Shortfall::Short,
                ..refused
            });
        }
        other => other?,
    };
    if joins_two_arms(
        boxes,
        &readers,
        (domain, band.zero()),
        (&pieces, &clipped),
        ([start.0, end.0], |k: usize| {
            chart_point(pcurve, windows[k].0.ends.0)
        }),
    ) {
        return Err(Shortfall::JoinsArms.into());
    }
    let n = windows.len() - 1;
    // A closed carrier whose image runs from one side of the chart to
    // another, across a wall's own seam, has end windows that do not hold
    // each other's ends.
    let closed = closes(ends)
        && !(windows[0].0.node || windows[n].0.node)
        && clipped[n].holds(start.0)
        && clipped[0].holds(end.0);
    let closing = (n > 0 && closed).then_some((n, 0));
    for (j, k) in (1..=n).map(|k| (k - 1, k)).chain(closing) {
        let overlap = meet(clipped[j], clipped[k]).ok_or(Shortfall::Undecided)?;
        let (w, e) = windows[j];
        link(
            boxes,
            partner,
            (domain, &readers, band.zero()),
            (pieces[j], pieces[k]),
            overlap,
            (chart_point(pcurve, w.ends.1), e),
        )?;
    }
    for ((k, q, end), which) in carrier_ends.into_iter().zip([0, 1]) {
        reaches_end(
            boxes,
            partner,
            (&readers, band.zero()),
            (pieces[k], clipped[k]),
            q,
            end,
        )
        .map_err(|e| match e {
            Shortfall::Undecided => Shortfall::EndUndecided(which),
            other => other,
        })?;
    }
    Ok(())
}

/// A box's side along axis `i` (0, 1, 2 for x, y, z).
fn side(b: Box3, i: usize) -> Interval {
    [b.x, b.y, b.z][i]
}

/// `b` with its side along axis `i` replaced.
fn with_side(b: Box3, i: usize, s: Interval) -> Box3 {
    let mut v = [b.x, b.y, b.z];
    v[i] = s;
    Box3 {
        x: v[0],
        y: v[1],
        z: v[2],
    }
}

/// A solution on a box's boundary, isolated: the region of the boundary
/// proved to hold it alone, and its enclosure.
#[derive(Debug)]
struct Isolated {
    /// The solution's enclosure, as the isolation left it. A reader whose
    /// question that leaves open narrows it ([`Isolated::narrow`]).
    root: Box3,
    /// Whether `root` is narrowed.
    narrowed: bool,
    /// The region holding it and no other solution: a face piece, or a
    /// fold's image of a box of its plane.
    region: Region,
}

impl Isolated {
    /// The enclosure narrowed by the operator that isolated it, from the
    /// image that did, until it stalls ([`narrow`]). A slice's isolation,
    /// which no reader compares, stays.
    fn narrow<T: CertifiedBounds>(&mut self, (s1, s2): (&Surface<T>, &Surface<T>)) {
        if core::mem::replace(&mut self.narrowed, true) {
            return;
        }
        self.root = match &self.region {
            Region::Face(_, Some((k, _))) => {
                narrowed(s1, s2, self.root, ((k + 1) % 3, (k + 2) % 3))
            }
            Region::Face(_, None) => self.root,
            Region::Fold { fold, at, .. } => fold.narrowed((s1, s2), *at),
        };
    }
}

/// Where an [`Isolated`] solution was proved the only one.
#[derive(Debug)]
enum Region {
    /// A closed piece of one face, and that face of the walk's box (its
    /// held axis, and whether at its high side) where the walk is over a
    /// box's boundary.
    Face(Box3, Option<(usize, bool)>),
    /// The fold's image of the box `over` of its plane, `at` the solution's
    /// enclosure there.
    Fold {
        fold: fold::Fold,
        over: [Interval; 2],
        at: [Interval; 2],
    },
}

/// The most times [`narrow`] reads an operator again. The loop ends sooner,
/// where the meet stalls. A choice.
///
/// The box it reached holds the solution at any count, and a listed branch's
/// witness stands at its centre (`super::pair::branch_witness`).
// work-bound: construction — a listed branch's witness stands at the centre of the box reached
pub(crate) const NARROWINGS: u32 = 64;

/// **An isolated solution's enclosure `q`, narrowed**: met with its
/// operator's image (`next` returns that meet, `None` where the image is
/// refused or misses `q`) until the meet stalls (`stalled`, given the
/// meet and the box it was read over), at most [`NARROWINGS`] times. The
/// image over a box holding the solution holds it too, so every meet
/// does.
pub(crate) fn narrow<B: Copy>(
    q: B,
    mut next: impl FnMut(B) -> Option<B>,
    stalled: impl Fn(B, B) -> bool,
) -> B {
    let mut q = q;
    for _ in 0..NARROWINGS {
        let Some(n) = next(q) else {
            return q;
        };
        let done = stalled(n, q);
        q = n;
        if done {
            return q;
        }
    }
    q
}

/// The end of a side, the high one where `hi`; `NaN` where it does not
/// certify.
fn end_of(i: Interval, hi: bool) -> f64 {
    if hi { certified_hi(i) } else { certified_lo(i) }
}

/// The meet of two boxes of a plane, side by side; `None` where a side
/// shares no point or does not certify.
fn meet_sides(a: [Interval; 2], b: [Interval; 2]) -> Option<[Interval; 2]> {
    let side = |a: Interval, b: Interval| {
        let (a, b) = (a.ends()?, b.ends()?);
        let (lo, hi) = (a.lo().max(b.lo()), a.hi().min(b.hi()));
        (lo <= hi).then(|| Interval::from_bounds(lo, hi))
    };
    Some([side(a[0], b[0])?, side(a[1], b[1])?])
}

/// Whether the meet `n` of a narrowing halves no side of the box `q` it
/// was read over: the operator contracts a regular solution's box
/// quadratically until the arithmetic's width, so past that it has
/// stalled.
fn stalled(n: [Interval; 2], q: [Interval; 2]) -> bool {
    (0..2).all(|k| extent(n[k]) >= 0.5 * extent(q[k]))
}

/// How far apart a side's ends stand, to rounding; `NaN` where it does
/// not certify.
fn extent(i: Interval) -> f64 {
    i.ends().map_or(f64::NAN, |i| i.hi() - i.lo())
}

/// Whether a Krawczyk image's side `k` lies strictly inside the side `s`
/// it was read over: one solution there.
fn inside(k: Interval, s: Interval) -> bool {
    certified_lo(k) > certified_lo(s) && certified_hi(k) < certified_hi(s)
}

/// Whether a Krawczyk image's side `k` misses the side `s` it was read
/// over: no solution there.
fn misses(k: Interval, s: Interval) -> bool {
    certified_hi(k) < certified_lo(s) || certified_lo(k) > certified_hi(s)
}

/// **The solutions of `f₁ = f₂ = 0` on the boundary of the box `r`**, each
/// counted once ([`Crossings::of`]).
struct Crossings {
    r: Box3,
    found: Vec<Isolated>,
    /// The solutions' enclosures ([`distinct`]).
    roots: Vec<Box3>,
}

impl Crossings {
    /// The solutions on the boundary of `r`, each in a box
    /// that holds exactly one ([`face_walk`] on each of its six faces, each
    /// solution counted once by [`distinct`], over the enclosures as found
    /// where they leave no pair open, else narrowed).
    ///
    /// `None` when a piece resolves no way within [`EXIT_DEPTH`] cuts, the
    /// walk passes [`EXIT_PIECES`], or two isolations neither read apart
    /// nor one inside the other's region.
    fn of<T: CertifiedBounds>((s1, s2): (&Surface<T>, &Surface<T>), r: Box3) -> Option<Self> {
        let mut found = Vec::new();
        let mut pieces = EXIT_PIECES;
        for k in 0..3 {
            for hi in [false, true] {
                let c = end_of(side(r, k), hi);
                let face = (with_side(r, k, pt(c)), k);
                let mut walk = Walk {
                    found: &mut found,
                    folds: Some((r, hi)),
                    pieces: &mut pieces,
                };
                face_walk(s1, s2, face, &mut walk)?;
            }
        }
        let roots = distinct(&found, r).or_else(|| {
            found.iter_mut().for_each(|iso| iso.narrow((s1, s2)));
            distinct(&found, r)
        })?;
        Some(Self { r, found, roots })
    }

    /// Each enclosure that meets the box `b` narrowed, and the solutions'
    /// formed again: all that may show a solution in `b`, since one there
    /// is in every enclosure of it.
    fn narrow_in<T: CertifiedBounds>(&mut self, s: (&Surface<T>, &Surface<T>), b: Box3) {
        (self.found.iter_mut())
            .filter(|iso| !iso.root.definitely_disjoint(b))
            .for_each(|iso| iso.narrow(s));
        // A narrower enclosure lies in every box and region that held it
        // and misses every one it missed, so no pair comes open.
        self.roots = distinct(&self.found, self.r)
            .unwrap_or_else(|| unreachable!("a narrowed crossing's pair was read"));
    }
}

/// [`Crossings::of`]'s enclosures.
pub(crate) fn face_roots<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    r: Box3,
) -> Option<Vec<Box3>> {
    Crossings::of((s1, s2), r).map(|c| c.roots)
}

/// **Each solution among `found` once**, by the meet of the enclosures
/// isolating it. Two isolations are one solution where one's enclosure
/// lies in the other's region, which holds one solution alone. They are
/// two where their enclosures are disjoint, or where they lie on two
/// faces of `r` that do not coincide (a box of no width along an axis
/// has its two faces there in one place), or on a face and a fold not
/// across it: a face piece's solution is strictly inside the piece along
/// the face, so inside the face, and on no other face of `r`.
///
/// `None` where a pair reads neither way.
fn distinct(found: &[Isolated], r: Box3) -> Option<Vec<Box3>> {
    let holds = |region: &Region, q: Box3| match region {
        Region::Face(piece, _) => q.contained_in(*piece),
        Region::Fold { fold, over, .. } => fold.holds(r, *over, q),
    };
    let flat = |k: usize| side(r, k).ends().and_then(Ends::point).is_some();
    let apart = |a: &Region, b: &Region| match (a, b) {
        (Region::Face(_, Some(f)), Region::Face(_, Some(g))) => {
            f != g && !(f.0 == g.0 && flat(f.0))
        }
        (Region::Face(_, Some(face)), Region::Fold { fold, .. })
        | (Region::Fold { fold, .. }, Region::Face(_, Some(face))) => !fold.across(*face),
        _ => false,
    };
    let mut owner: Vec<usize> = (0..found.len()).collect();
    for j in 0..found.len() {
        for i in 0..j {
            let (a, b) = (&found[i], &found[j]);
            if a.root.definitely_disjoint(b.root) || apart(&a.region, &b.region) {
                continue;
            }
            if !(holds(&a.region, b.root) || holds(&b.region, a.root)) {
                return None;
            }
            let (oi, oj) = (owner[i], owner[j]);
            for o in &mut owner {
                if *o == oj {
                    *o = oi;
                }
            }
        }
    }
    let mut roots: Vec<(usize, Box3)> = Vec::new();
    for (i, iso) in found.iter().enumerate() {
        match roots.iter_mut().find(|(o, _)| *o == owner[i]) {
            Some((_, q)) => *q = q.meet_sound(iso.root),
            None => roots.push((owner[i], iso.root)),
        }
    }
    Some(roots.into_iter().map(|(_, q)| q).collect())
}

/// One face walk's state: where its isolations go, whether it reads folds,
/// and the pieces its box may still read.
struct Walk<'w> {
    /// The isolations found.
    found: &'w mut Vec<Isolated>,
    /// The box whose boundary the face lies on, and whether the face is at
    /// its high side along the held axis, where the walk reads folds across
    /// the box's edges and corners.
    folds: Option<(Box3, bool)>,
    /// The budget [`EXIT_PIECES`] counts down.
    pieces: &'w mut Budget,
}

/// The faces of `r` a piece of its face `k` (at its high side where
/// `hi`) lies against: that face, and each face across an edge the piece
/// touches. `None` for a piece touching both edges along one axis.
fn held_at(r: Box3, (x, k, hi): (Box3, usize, bool)) -> Option<Vec<(usize, bool)>> {
    let mut held = vec![(k, hi)];
    for a in [(k + 1) % 3, (k + 2) % 3] {
        let (s, b) = (side(x, a).ends()?, side(r, a).ends()?);
        match (s.lo() == b.lo(), s.hi() == b.hi()) {
            (true, true) => return None,
            (true, false) => held.push((a, false)),
            (false, true) => held.push((a, true)),
            (false, false) => {}
        }
    }
    Some(held)
}

/// **The fold across the edge or corner a face piece touches**, read
/// over the piece's reach ([`fold::Fold::about_piece`]) where the face's
/// own Krawczyk image (along its free axes `(i, j)`) reaches one of
/// those edges, or is refused. The image holds every solution in the
/// piece, so where it reaches none of them the piece holds no solution
/// on an edge, and the face's own cuts go on. `Some` where the fold
/// proves one solution there or none, the one pushed onto `walk`.
fn fold_piece<T: CertifiedBounds>(
    (s1, s2): (&Surface<T>, &Surface<T>),
    (x, k, ij): (Box3, usize, (usize, usize)),
    (grads, image): ([[Interval; 3]; 2], Option<(Interval, Interval)>),
    walk: &mut Walk<'_>,
) -> Option<()> {
    let (r, hi) = walk.folds?;
    let held = held_at(r, (x, k, hi))?;
    if held.len() < 2 {
        return None;
    }
    if let Some((ki, kj)) = image {
        let along = |a: usize| if a == ij.0 { ki } else { kj };
        let reaches = |&(a, hi): &(usize, bool)| {
            let (own, edge) = (end_of(along(a), hi), end_of(side(r, a), hi));
            if hi { own >= edge } else { own <= edge }
        };
        if !held[1..].iter().any(reaches) {
            return None;
        }
    }
    let f = fold::Fold::about(r, &held, x, grads)?;
    let w = f.about_piece(x)?;
    match f.read((s1, s2), r, w)? {
        fold::Read::None => {}
        fold::Read::One(at, root) => walk.found.push(Isolated {
            root,
            narrowed: false,
            region: Region::Fold {
                fold: f,
                over: w,
                at,
            },
        }),
    }
    Some(())
}

/// The solutions on the face `x` held at axis `k`, pushed onto `walk`.
/// Each face piece is treated one of five ways:
/// - dropped where `f₁` or `f₂` is zero-free over it;
/// - kept where the Krawczyk operator of the pair restricted to the face
///   maps it strictly into its own interior (one solution, enclosed by
///   the image);
/// - dropped where the image misses it;
/// - where it touches an edge of the walk's box, read on the fold across
///   that edge or corner ([`fold_piece`]), which keeps a solution on the
///   edge as a face's own piece cannot;
/// - cut otherwise.
///
/// At [`EXIT_DEPTH`], a piece is read once more grown across its cuts,
/// which holds a solution on a cut strictly inside.
///
/// `None` when a piece resolves no way, or the walk passes
/// [`EXIT_PIECES`].
fn face_walk<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    (whole, k): (Box3, usize),
    walk: &mut Walk<'_>,
) -> Option<()> {
    let (i, j) = ((k + 1) % 3, (k + 2) % 3);
    let mut budget = *walk.pieces;
    let walked = bisect_within([(whole, 0)], &mut budget, |(x, depth)| {
        let f1 = FormOver::of(s1, x);
        if sign(f1.sign).is_some() {
            return Step::Settled;
        }
        let f2 = FormOver::of(s2, x);
        if sign(f2.sign).is_some() {
            return Step::Settled;
        }
        let grads = [f1.gradient(), f2.gradient()];
        let image = image_with(x, (i, j), grads, |m| [f1.value_at(m), f2.value_at(m)]);
        let face = walk.folds.map(|(_, hi)| (k, hi));
        match image.and_then(|k| classify(x, (i, j), k)) {
            Some(Krawczyk::One(root)) => {
                walk.found.push(Isolated {
                    root,
                    narrowed: false,
                    region: Region::Face(x, face),
                });
                return Step::Settled;
            }
            Some(Krawczyk::None) => return Step::Settled,
            None => {}
        }
        if fold_piece((s1, s2), (x, k, (i, j)), (grads, image), walk).is_some() {
            return Step::Settled;
        }
        if depth >= EXIT_DEPTH {
            return match grown(s1, s2, (x, whole), (i, j)) {
                Some(Krawczyk::One(root)) => {
                    walk.found.push(Isolated {
                        root,
                        narrowed: false,
                        region: Region::Face(grow(x, whole, (i, j)), face),
                    });
                    Step::Settled
                }
                Some(Krawczyk::None) => Step::Settled,
                None => Step::Stop(()),
            };
        }
        let span = |a: usize| extent(side(x, a));
        let a = if span(i) >= span(j) { i } else { j };
        let Some(s) = side(x, a).ends() else {
            return Step::Stop(());
        };
        let cut = s.lo() + EXIT_CUT * (s.hi() - s.lo());
        Step::Halve([
            (
                with_side(x, a, Interval::from_bounds(s.lo(), cut)),
                depth + 1,
            ),
            (
                with_side(x, a, Interval::from_bounds(cut, s.hi())),
                depth + 1,
            ),
        ])
    });
    *walk.pieces = budget;
    if !matches!(walked, Ok(None)) {
        return None;
    }
    Some(())
}

/// The piece `x` grown by its own width past each side along its free
/// axes `(i, j)`, cut to its face `whole`.
fn grow(x: Box3, whole: Box3, (i, j): (usize, usize)) -> Box3 {
    [i, j].into_iter().fold(x, |b, a| {
        let grown = side(x, a).ends().zip(side(whole, a).ends()).map_or_else(
            || Interval::from_bounds(f64::NAN, f64::NAN),
            |(s, f)| {
                let h = s.hi() - s.lo();
                Interval::from_bounds((s.lo() - h).max(f.lo()), (s.hi() + h).min(f.hi()))
            },
        );
        with_side(b, a, grown)
    })
}

/// [`krawczyk`] over the piece `x` grown across its cuts ([`grow`]).
fn grown<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    (x, whole): (Box3, Box3),
    ij: (usize, usize),
) -> Option<Krawczyk> {
    krawczyk(s1, s2, grow(x, whole, ij), ij)
}

/// A face solution's enclosure `root`, along the face's free axes
/// `(i, j)`, narrowed by its Krawczyk image ([`narrow`]).
fn narrowed<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    root: Box3,
    (i, j): (usize, usize),
) -> Box3 {
    let on = |w: [Interval; 2]| with_side(with_side(root, i, w[0]), j, w[1]);
    let w = narrow(
        [side(root, i), side(root, j)],
        |w| meet_sides(w, image(s1, s2, on(w), (i, j)).map(|(a, b)| [a, b])?),
        stalled,
    );
    on(w)
}

/// What the Krawczyk test proved over a face piece.
enum Krawczyk {
    /// Exactly one solution, inside this box.
    One(Box3),
    /// No solution.
    None,
}

/// The Krawczyk operator of `(f₁, f₂)` over the face piece `x`, in its
/// two free axes `(i, j)`: `K = m − Y·F(m) + (I − Y·J(x))·(x − m)`, with
/// `Y` the inverse of `J`'s midpoint. `Y` only preconditions; any `Y`
/// keeps the test sound.
///
/// - `K` strictly inside `x` proves exactly one solution in `x`, and that
///   it lies in `K`.
/// - `K` missing `x` proves none.
/// - `None` when it proves neither.
fn krawczyk<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    x: Box3,
    ij: (usize, usize),
) -> Option<Krawczyk> {
    classify(x, ij, image(s1, s2, x, ij)?)
}

/// What the Krawczyk image `(ki, kj)` proves over the piece `x`
/// ([`krawczyk`]).
fn classify(x: Box3, (i, j): (usize, usize), (ki, kj): (Interval, Interval)) -> Option<Krawczyk> {
    let (xi, xj) = (side(x, i), side(x, j));
    if inside(ki, xi) && inside(kj, xj) {
        Some(Krawczyk::One(with_side(with_side(x, i, ki), j, kj)))
    } else if misses(ki, xi) || misses(kj, xj) {
        Some(Krawczyk::None)
    } else {
        None
    }
}

/// [`krawczyk`]'s image `K` over `x`, along its free axes `(i, j)`;
/// `None` where an enclosure is refused or `J`'s midpoint is singular.
fn image<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    x: Box3,
    ij: (usize, usize),
) -> Option<(Interval, Interval)> {
    let grads = [
        implicit_gradient_enclosure(s1, x),
        implicit_gradient_enclosure(s2, x),
    ];
    image_with(x, ij, grads, |m| [s1, s2].map(|s| implicit_enclosure(s, m)))
}

/// [`image`] over `x`, given the pair's gradients over it and its values
/// over a box.
fn image_with(
    x: Box3,
    (i, j): (usize, usize),
    [g1, g2]: [[Interval; 3]; 2],
    values: impl FnOnce(Box3) -> [Interval; 2],
) -> Option<(Interval, Interval)> {
    let (xi, xj) = (side(x, i), side(x, j));
    if !(xi.is_certified() && xj.is_certified()) {
        return None;
    }
    let (mi, mj) = (xi.middle()?, xj.middle()?);
    let jac = [[g1[i], g1[j]], [g2[i], g2[j]]];
    if !jac.iter().flatten().all(|v| v.is_certified()) {
        return None;
    }
    let mid = |v: Interval| v.middle().unwrap_or(f64::NAN);
    let (a, b, c, d) = (
        mid(jac[0][0]),
        mid(jac[0][1]),
        mid(jac[1][0]),
        mid(jac[1][1]),
    );
    let det = a * d - b * c;
    if !det.is_finite() || det == 0.0 {
        return None;
    }
    let m = with_side(with_side(x, i, pt(mi)), j, pt(mj));
    let [f1, f2] = values(m);
    let y = [[d / det, -b / det], [-c / det, a / det]].map(|row| row.map(pt));
    let (di, dj) = (xi - pt(mi), xj - pt(mj));
    let row = |r: usize, m: f64| {
        let yf = y[r][0] * f1 + y[r][1] * f2;
        let ci = pt(if r == 0 { 1.0 } else { 0.0 }) - (y[r][0] * jac[0][0] + y[r][1] * jac[1][0]);
        let cj = pt(if r == 1 { 1.0 } else { 0.0 }) - (y[r][0] * jac[0][1] + y[r][1] * jac[1][1]);
        pt(m) - yf + ci * di + cj * dj
    };
    let (ki, kj) = (row(0, mi), row(1, mj));
    (ki.is_certified() && kj.is_certified()).then_some((ki, kj))
}

/// **The box `r`'s piece reaches the carrier's end `at`**, `k` the
/// axis the carrier runs most along there.
/// - The slice of `r` through the end across axis `k` holds a solution
///   (Krawczyk on that face).
/// - Or a box about the end of diameter `eps`, cut to `r`, holds one on
///   its boundary: the locus within ε of the carrier's end.
///
/// [`Shortfall::Short`] only where both are certified not so: the
/// slice's walk resolved with no root, and the box about the end is
/// disjoint from `r` or its walk resolved with none. An end whose slice
/// lies outside `r` along `k` (a carrier leaving a search's box, which
/// a search does not hand over) is [`Shortfall::Undecided`].
fn r3_reaches_end<T: CertifiedBounds>(
    (s1, s2): (&Surface<T>, &Surface<T>),
    r: Box3,
    (at, k): (Box3, usize),
    eps: f64,
) -> Result<(), Shortfall> {
    if ![at.x, at.y, at.z, r.x, r.y, r.z]
        .iter()
        .all(|i| i.is_certified())
    {
        return Err(Shortfall::Undecided);
    }
    let mid = |i: Interval| i.middle().unwrap_or(f64::NAN);
    let c = mid(side(at, k));
    if !(certified_lo(side(r, k)) <= c && c <= certified_hi(side(r, k))) {
        return Err(Shortfall::Undecided);
    }
    let mut roots = Vec::new();
    let mut pieces = EXIT_PIECES;
    let mut walk = Walk {
        found: &mut roots,
        folds: None,
        pieces: &mut pieces,
    };
    let sliced = face_walk(s1, s2, (with_side(r, k, pt(c)), k), &mut walk);
    if !roots.is_empty() {
        return Ok(());
    }
    // A half-width of eps/(2√3) less the end's own width keeps the box
    // and the end inside a ball of diameter eps.
    let h = 0.5 * eps / 3f64.sqrt();
    let about = |i: Interval| {
        let (m, h) = (mid(i), h - 0.5 * extent(i));
        (h > 0.0).then(|| Interval::from_bounds(m - h, m + h))
    };
    let ball = (|| {
        Some(Box3 {
            x: about(at.x)?,
            y: about(at.y)?,
            z: about(at.z)?,
        })
    })();
    // Disjoint along some axis: no solution of `r` lies in the ball.
    let apart = |b: Box3| {
        [(b.x, r.x), (b.y, r.y), (b.z, r.z)]
            .iter()
            .any(|&(p, q)| misses(p, q))
    };
    let near = match ball {
        None => Near::Unknown,
        Some(b) if apart(b) => Near::Far,
        Some(b) => match b.intersection(r).and_then(|b| face_roots(s1, s2, b)) {
            Some(v) if !v.is_empty() => Near::Found,
            Some(_) => Near::Far,
            None => Near::Unknown,
        },
    };
    match (near, sliced) {
        (Near::Found, _) => Ok(()),
        (Near::Far, Some(())) => Err(Shortfall::Short),
        _ => Err(Shortfall::Undecided),
    }
}

/// The axis a direction runs most along.
pub(crate) fn dominant_axis(e: [f64; 3]) -> usize {
    let a = e.map(f64::abs);
    if a[0] >= a[1] && a[0] >= a[2] {
        0
    } else if a[1] >= a[2] {
        1
    } else {
        2
    }
}

/// **Whether a carrier whose ends these enclose may close**: they are not
/// read apart. An open carrier so short of closing owes the closing link
/// too, which only refuses more.
fn closes([start, end]: [Box3; 2]) -> bool {
    !start.definitely_disjoint(end)
}

/// One end of an ℝ³ chain ([`one_arc_r3`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum ChainEnd {
    /// An arc's: the carrier's end point there, and the axis the carrier
    /// runs most along there.
    At(Box3, usize),
    /// A node's (C2's node end): the chain's box at that end is the
    /// node's cube, whose claim is the node's own reading, read before
    /// the chain is (`super::certify`'s `cube_ends`): the node, a cone's
    /// apex or a crossing tangency, is the cube's only tangency of the
    /// pair, within the band of the carrier's end. What it waives there is bounded by the cube:
    /// the transverse enclosure and the count of its boundary solutions
    /// are not read, the node's arcs meeting in it.
    Node,
}

/// **The ℝ³ chain's solution set is one arc, and it spans the
/// carrier** (module docs).
///
/// - **Hypothesis:** a zero-free `(∇f₁ × ∇f₂)·e` over every box, each
///   cut to the box `searched` where a search clips to one, but a
///   node's cube at an end ([`ChainEnd::Node`]).
/// - **Each box:** exactly two simple solutions on its boundary
///   ([`Crossings::of`]), or it is a node's cube.
/// - **Consecutive boxes:** they share their piece where a boundary
///   solution of either lies in the other, which then holds it too; a
///   box beside a node's cube has a boundary solution in the cube.
/// - **The last box and the first:** they share a point of their pieces
///   too, where the carrier's ends are not read apart ([`closes`]) and
///   neither is a node. Otherwise the link is not asked and `Ok` says
///   nothing of it. Of two boxes it is the link that they have already.
/// - **The carrier's ends:** the first box's piece reaches the carrier's
///   start, the last box's its end ([`r3_reaches_end`]), where `ends`
///   holds each end's point and the axis the carrier runs most along
///   there; a node's cube holds the carrier's end, the node.
///
/// # Errors
///
/// The first [`Shortfall`] met, boxes in order, then links in order,
/// the closing one last, then the start and the end.
pub(crate) fn one_arc_r3<T: CertifiedBounds>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    (boxes, searched): (&[Box3], Option<Box3>),
    ends: [ChainEnd; 2],
    eps: f64,
) -> Result<(), Shortfall> {
    let cut = boxes
        .iter()
        .map(|b| searched.map_or(Some(*b), |s| b.intersection(s)))
        .collect::<Option<Vec<Box3>>>()
        .ok_or(Shortfall::Undecided)?;
    let Some(n) = cut.len().checked_sub(1) else {
        return Err(Shortfall::Undecided);
    };
    let node = |k: usize| {
        (k == 0 && matches!(ends[0], ChainEnd::Node))
            || (k == n && matches!(ends[1], ChainEnd::Node))
    };
    // A chain of node cubes alone reads no arc: the cover keeps a box
    // beside every cube (`super::certify`'s `NodeCubes::kept`), so this
    // is a chain no tube builds.
    if (0..=n).all(node) {
        return Err(Shortfall::Undecided);
    }
    let mut roots = Vec::with_capacity(cut.len());
    for (k, r) in cut.iter().enumerate() {
        if node(k) {
            roots.push(None);
            continue;
        }
        match Crossings::of((s1, s2), *r) {
            Some(v) if v.roots.len() == 2 => roots.push(Some(v)),
            #[allow(clippy::cast_possible_truncation)]
            Some(v) => return Err(Shortfall::Count(v.roots.len() as u32)),
            None => return Err(Shortfall::Undecided),
        }
    }
    // Whether a solution on one box's boundary lies in the other box. A
    // node's cube has none of its own, so two cubes share no piece.
    let mut into = |from: usize, to: usize, narrowed: bool| {
        roots[from].as_mut().is_some_and(|c| {
            if narrowed {
                c.narrow_in((s1, s2), cut[to]);
            }
            c.roots.iter().any(|q| q.contained_in(cut[to]))
        })
    };
    let closed = matches!(ends, [ChainEnd::At(a, _), ChainEnd::At(b, _)] if closes([a, b]));
    let closing = (n > 0 && closed).then_some((n, 0));
    for (j, k) in (1..cut.len()).map(|k| (k - 1, k)).chain(closing) {
        // As the enclosures were found, then narrowed.
        let shared = [false, true]
            .into_iter()
            .any(|narrowed| into(j, k, narrowed) || into(k, j, narrowed));
        if !shared {
            return Err(Shortfall::Unlinked);
        }
    }
    let reaches = |r: Box3, end: ChainEnd| match end {
        ChainEnd::Node => Ok(()),
        ChainEnd::At(at, axis) => r3_reaches_end((s1, s2), r, (at, axis), eps),
    };
    reaches(cut[0], ends[0])?;
    reaches(cut[n], ends[1])
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    //! Each row here is the one a removed or loosened arm of the proof
    //! turns red; the arm it guards is named in its doc.

    use geom::{NurbsCurve2, NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Interval, Point2, Point3, Vec3};

    use super::super::ChartAxis;
    use super::super::certify::chart_tube;
    use super::super::enclose::{Box3, ChartPhi, NurbsBoxes, UvWindow};
    use super::super::exhaust::UvRect;
    use super::{
        ChainEnd, Crossings, EXIT_PIECES, Isolated, Krawczyk, Region, Shortfall, Walk,
        boundary_zeros, distinct, edge_runs, face_roots, face_walk, fold, krawczyk, one_arc_r3, pt,
        side, with_side,
    };

    use geom_core::test_support::RawEnds as _;

    /// [`super::one_arc`]'s shortfall alone.
    fn one_arc<'p>(
        boxes: &NurbsBoxes<'_, f64>,
        partner: impl Into<ChartPhi<'p>>,
        whole: (UvRect, Band),
        pcurve: &NurbsCurve2<f64>,
        windows: &[(super::ChartWindow, (f64, f64))],
        ends: [Box3; 2],
    ) -> Result<(), Shortfall> {
        super::one_arc(boxes, partner, whole, pcurve, windows, ends).map_err(|e| e.shortfall)
    }

    /// A biquadratic graph `z = g(x) + h(y)` over `[0, 1]²` from the
    /// Bernstein coefficients of `g` and `h`, with `(u, v) = (x, y)`.
    fn biq(g: [f64; 3], h: [f64; 3]) -> NurbsSurface<f64> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|i| {
                Point3::new(
                    0.5 * f64::from(i / 3),
                    0.5 * f64::from(i % 3),
                    g[(i / 3) as usize] + h[(i % 3) as usize],
                )
            })
            .collect();
        NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
    }

    /// [`biq`]'s wall with its heights known to `slack`.
    fn known_to(wall: &NurbsSurface<f64>, slack: f64) -> NurbsSurface<Interval> {
        let control = wall
            .control()
            .iter()
            .map(|p| {
                let z = Interval::from_bounds(p.z - slack, p.z + slack);
                Point3::new(pt(p.x), pt(p.y), z)
            })
            .collect();
        let knots = || {
            let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            geom_core::spline::Knots::from(k).fixture_at(pt)
        };
        NurbsSurface::new(knots(), knots(), control, vec![pt(1.0); 9]).unwrap()
    }

    /// The plane `z = 0`, by its form.
    fn ground() -> super::super::residual::ImplicitForm {
        super::super::residual::ImplicitForm::of(&geom::Surface::Plane {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
        })
        .expect("a plane has a form")
    }

    fn rect(u: (f64, f64), v: (f64, f64)) -> UvRect {
        UvRect { u, v }
    }

    /// The reviewer's fold (`ssi_limb3_one_arc.rs`), at ε = 1e-9, over
    /// its own `[0, 1]²` chart: `u` runs `x ∈ [−1.5w, 1.8w]`, `v` runs
    /// `y ∈ [0, L]`. Two arcs, each from a `v` side to the low `u` side;
    /// `u0` is the chart's `x = 0`.
    fn fold() -> (NurbsSurface<f64>, f64) {
        let beta = 1e-9;
        let c = 80.0 * beta;
        let a = 0.28 * c * c / beta;
        let w = beta / c;
        let (x0, x1) = (-1.5 * w, 1.8 * w);
        let g = |x: f64| c * x + a * x * x;
        let gb = [g(x0), g(x0) + 0.5 * (x1 - x0) * (c + 2.0 * a * x0), g(x1)];
        let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let (xs, ys) = ([x0, 0.5 * (x0 + x1), x1], [0.0, 0.6 * w, 1.2 * w]);
        let control = (0..9)
            .map(|i| {
                Point3::new(
                    xs[i / 3],
                    ys[i % 3],
                    gb[i / 3] + [0.0, 2.0 * beta, 0.0][i % 3],
                )
            })
            .collect();
        let wall = NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap();
        (wall, -x0 / (x1 - x0))
    }

    /// The straight pcurve `u = u0` across the fold's gap, in `spans`
    /// equal spans.
    fn across(u0: f64, spans: u32) -> NurbsCurve2<f64> {
        let mut knots = vec![0.0];
        knots.extend((0..=spans).map(|k| f64::from(k) / f64::from(spans)));
        knots.push(1.0);
        let pts = (0..=spans)
            .map(|k| Point2::new(u0, f64::from(k) / f64::from(spans)))
            .collect();
        NurbsCurve2::new(
            KnotVector::clamped(knots, 1).unwrap(),
            pts,
            vec![1.0; spans as usize + 1],
        )
        .unwrap()
    }

    /// A window's end is a parameter the walk chose in `f64`, so the
    /// pcurve point read there is a function of an unknown at `Sym`; a
    /// constant parameter would re-value to its own bits.
    #[test]
    fn a_window_ends_parameter_enters_as_a_computed_value() {
        use geom_core::sym::revalue::revalue;
        use geom_core::sym::with_session;
        use geom_core::{Real, Sym, SymBudget};
        type S = Sym<f64>;
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let none = |_| None;
        let (revalued, _) = with_session(budget, || {
            let pc = across(0.25, 2).fixture_at(S::from_f64);
            let p = super::pcurve_at(&pc, 0.3).expect("0.3 is on the pcurve");
            (revalue(p.x.node(), &none), revalue(p.y.node(), &none))
        });
        assert_eq!(
            revalued,
            (None, None),
            "the point reads the walk's parameter"
        );
    }

    /// The fold's run band, at its ε.
    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// The wall's points at a pcurve's two ends, the carrier's ends.
    fn ends_on(wall: &NurbsSurface<f64>, pc: &NurbsCurve2<f64>) -> [Box3; 2] {
        let (t0, t1) = pc.domain();
        [t0, t1].map(|t| {
            let q = pc.eval(t);
            let p = wall.eval(q.x, q.y);
            bx((p.x, p.x), (p.y, p.y), (p.z, p.z))
        })
    }

    /// The probe's windows with their `e⊥`, for a straight pcurve along
    /// `v`: `e⊥ = (−1, 0)`.
    fn windows(pc: &NurbsCurve2<f64>, pad: (f64, f64)) -> Vec<(super::ChartWindow, (f64, f64))> {
        chart_tube(
            pc,
            pad,
            [None, None],
            super::super::certify::ChartLayout::Runs,
        )
        .unwrap()
        .into_iter()
        .map(|w| (w, (-1.0, 0.0)))
        .collect()
    }

    /// **The count is two, not "some" or "at least two".** The fold's
    /// whole wall holds both arcs; its boundary holds their four ends,
    /// and a window over it is refused by its count. Red under
    /// `boundary_zeros(..) == Some(2)` loosened to `.is_some()` or
    /// `>= Some(2)`: the lone window then reaches its ends, and the
    /// refusal changes cause.
    #[test]
    fn a_window_holding_two_arcs_is_refused_by_its_count_of_four() {
        let (wall, u0) = fold();
        let boxes = NurbsBoxes::new(&wall);
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        assert_eq!(boundary_zeros(&boxes, &ground(), whole), Some(4));
        let pc = across(u0, 1);
        let found = one_arc(
            &boxes,
            &ground(),
            (whole, band()),
            &pc,
            &windows(&pc, (3.0, 8.0)),
            ends_on(&wall, &pc),
        );
        assert_eq!(found, Err(Shortfall::Count(4)));
    }

    /// **Consecutive windows must share their piece.** Cut the same
    /// pcurve into two spans with a pad across the gap that keeps each
    /// window on one arc: the lower window holds one arc's ends, the
    /// upper the other's, two each, and no zero joins them across the
    /// gap. Red under the chart link forced true.
    #[test]
    fn two_windows_on_two_arcs_do_not_link() {
        let (wall, u0) = fold();
        let boxes = NurbsBoxes::new(&wall);
        let pc = across(u0, 2);
        let ws = windows(&pc, (3.0, 0.1));
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        for (w, _) in &ws {
            let r = super::meet(w.rect, whole).unwrap();
            assert_eq!(
                boundary_zeros(&boxes, &ground(), r),
                Some(2),
                "FIXTURE: window {r:?} holds one arc's two ends"
            );
        }
        assert_eq!(
            one_arc(
                &boxes,
                &ground(),
                (whole, band()),
                &pc,
                &ws,
                ends_on(&wall, &pc)
            ),
            Err(Shortfall::Unlinked)
        );
    }

    /// **A touch at a corner is no crossing.** `z = 0.5 − x + y` meets
    /// `z = 0` in a line through the corner `(0.5, 0)` of `[0, 0.5]²`,
    /// and `φ ≥ 0` on both edges there: the corner's runs have agreeing
    /// outer signs, which could hold none or two. Red under that arm
    /// counted as none, and under an unsigned run end read as signed.
    #[test]
    fn a_touch_at_a_corner_resolves_no_count() {
        let wall = biq([0.5, 0.0, -0.5], [0.0, 0.5, 1.0]);
        let boxes = NurbsBoxes::new(&wall);
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.0, 0.5), (0.0, 0.5))),
            None
        );
        // The control: the same line crossing a box's sides is two.
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.25, 0.75), (0.0, 0.5))),
            Some(2)
        );
    }

    /// **A crossing at a window's corner counts once.** `z = ½ − x + ½y`
    /// meets `z = 0` in the line `y = 2x − 1`, which leaves
    /// `[½, 1] × [0, ½]` at its corner `(½, 0)`, the outer signs there
    /// differing, and at `(¾, ½)` inside its top edge. Red under a corner
    /// of no certified sign read as no count.
    #[test]
    fn a_crossing_at_a_windows_corner_counts_once() {
        let wall = biq([0.5, 0.0, -0.5], [0.0, 0.25, 0.5]);
        let boxes = NurbsBoxes::new(&wall);
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.5, 1.0), (0.0, 0.5))),
            Some(2)
        );
    }

    /// **A touch inside an edge is no crossing.** `z = (x − ½)² + y − ¼`
    /// touches the edge `y = ¼` of `[0, 1] × [¼, 1]` at `x = ½` from
    /// outside. No piece there is zero-free or monotone. Red under a run
    /// marked monotone with no slope proof. The control is dyadic so the
    /// touch is exact: on `z = (x − ½)² + y − 0.2` built in `f64` the
    /// stored wall clears `y = 0.2` by `1.1e-17` (its control sums
    /// round), and a walk with a tight enough slope and midpoint rightly
    /// reads that edge clear.
    #[test]
    fn a_touch_inside_an_edge_resolves_no_count() {
        let wall = biq([0.25, -0.25, 0.25], [-0.25, 0.25, 0.75]);
        let boxes = NurbsBoxes::new(&wall);
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.0, 1.0), (0.25, 1.0))),
            None
        );
        // The touched edge itself refuses, rather than walking past it.
        let mut pieces = super::EXIT_PIECES;
        assert!(
            edge_runs(&boxes, &ground(), (true, 0.25, (0.0, 1.0)), &mut pieces).is_none(),
            "the touched edge resolved"
        );
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.0, 1.0), (0.125, 1.0))),
            Some(2),
            "the control: the edge below cuts the parabola twice"
        );
    }

    /// **A point's box encloses the surface's exact point at `f64`.**
    /// `z = (x − ½)² + y − ¼` on dyadic control, so at `(½ ∓ 2⁻ᵏ, ½)`
    /// (the parameters `(½ ∓ 2⁻ᵏ, ¼)`) the exact height is `2⁻²ᵏ`, an
    /// `f64`, far below the rounding of the `+¼ − ¼` the evaluation
    /// cancels. A zero-width window's box is its midpoint value alone:
    /// red when that value is the lane's own `f64` evaluation, which
    /// lands off the exact point (`2.08e-16` for `2.22e-16` at `k = 26`),
    /// whatever the slope term.
    #[test]
    fn a_point_windows_box_encloses_the_exact_point() {
        let wall = biq([0.25, -0.25, 0.25], [-0.25, 0.25, 0.75]);
        let boxes = NurbsBoxes::new(&wall);
        for k in 20..=40 {
            let h = 2.0_f64.powi(-k);
            for u in [0.5 - h, 0.5 + h] {
                let w = UvWindow::new(u, u, 0.25, 0.25).expect("a point window");
                let z = boxes.rect_box(w).z;
                let exact = h * h;
                assert!(
                    z.lo() <= exact && exact <= z.hi(),
                    "u = {u:e}: [{:e}, {:e}] misses the exact {exact:e}",
                    z.lo(),
                    z.hi()
                );
            }
        }
    }

    /// **A point's box is as narrow far from the origin as near it.**
    /// The certified midpoint is read about the window's corner control
    /// point too, so its width scales with the window's extent: the same
    /// dyadic wall moved by `2⁹` m in each axis (exactly), its control
    /// widened by an ulp of `2⁹` so that no double-word reading applies
    /// (it reads points only), reads each coordinate within six ulps of
    /// `2⁹` (5 measured, the widening itself 2). Red where the sum is
    /// taken about the origin alone, whose every term rounds at `2⁹`'s
    /// ulp (35 measured).
    #[test]
    fn a_far_walls_point_box_is_as_narrow_as_a_near_ones() {
        let mut rng = test_utils::fuzz::start("rect-box-far-midpoint");
        let far = 512.0;
        let ulp = far * f64::EPSILON;
        let pad = ulp;
        let mut worst = 0.0_f64;
        for _ in 0..test_utils::fuzz::scaled(40) {
            let dyadic = |rng: &mut test_utils::fuzz::Rng| (rng.range(-64.0, 64.0)).round() / 64.0;
            let g = [0.0; 3].map(|_| dyadic(&mut rng));
            let h = [0.0; 3].map(|_| dyadic(&mut rng));
            let near = biq(g, h);
            let thick = |x: f64| Interval::from_bounds(x + far - pad, x + far + pad);
            let moved = NurbsSurface::new(
                near.knot_values_u()
                    .fixture_at(|x| Interval::from_bounds(x, x)),
                near.knot_values_v()
                    .fixture_at(|x| Interval::from_bounds(x, x)),
                near.control()
                    .iter()
                    .map(|p| Point3::new(thick(p.x), thick(p.y), thick(p.z)))
                    .collect(),
                near.weights()
                    .iter()
                    .map(|&w| Interval::from_bounds(w, w))
                    .collect(),
            )
            .expect("the moved wall");
            let boxes = NurbsBoxes::new(&moved);
            let (u, v) = (rng.range(0.0, 1.0), rng.range(0.0, 1.0));
            let b = boxes.rect_box(UvWindow::new(u, u, v, v).expect("a point window"));
            for c in [b.x, b.y, b.z] {
                worst = worst.max((c.hi() - c.lo()) / ulp);
            }
        }
        assert!(
            worst <= 6.0,
            "a point box {worst} ulps of 2⁹ wide; {}",
            test_utils::fuzz::replay()
        );
    }

    /// **A window's box holds `S` at the window's own corners.** On the
    /// line `z = 1000x − 500`, the window `u ∈ [½, ½ + 3·2⁻⁵³]` at
    /// `v = ¼`: its rounded midpoint lies `2⁻⁵²` above `½` while its
    /// rounded half-width is `1.5·2⁻⁵³`, so `[um − hu, um + hu]` misses
    /// `u = ½`, where `S` is exactly `0`. The box takes the offsets
    /// `[u0 − um, u1 − um]` rounded outward, and holds both corners'
    /// exact heights. Red under `±hu`.
    #[test]
    fn a_windows_box_holds_its_own_corners() {
        let wall = biq([-500.0, 0.0, 500.0], [0.0, 0.0, 0.0]);
        let boxes = NurbsBoxes::new(&wall);
        let (u0, u1) = (0.5, 0.5 + 3.0 * 2.0_f64.powi(-53));
        let z = boxes
            .rect_box(UvWindow::new(u0, u1, 0.25, 0.25).expect("a window"))
            .z;
        // `1000·(u − ½)` at each corner, exactly.
        for exact in [0.0, 3000.0 * 2.0_f64.powi(-53)] {
            assert!(
                z.lo() <= exact && exact <= z.hi(),
                "{z:?} misses the corner height {exact:e}"
            );
        }
    }

    fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Box3 {
        Box3 {
            x: Interval::from_bounds(x.0, x.1),
            y: Interval::from_bounds(y.0, y.1),
            z: Interval::from_bounds(z.0, z.1),
        }
    }

    fn plane(origin: Point3<f64>, normal: Vec3<f64>) -> Surface<f64> {
        let u = if normal.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let u = (u - normal * u.dot(normal)) / (u - normal * u.dot(normal)).norm();
        Surface::Plane {
            frame: geom::Frame::new(origin, normal, u),
        }
    }

    /// **A face graze is no crossing.** The unit sphere meets `z = 0` in
    /// the unit circle, which touches the face `x = 1` of
    /// `[0.5, 1] × [−0.3, 0.3] × [−0.1, 0.1]` at `(1, 0, 0)`; Krawczyk
    /// cannot isolate a tangential root. Red under the face walk's depth
    /// cut dropping its piece.
    #[test]
    fn a_face_graze_resolves_no_count() {
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let ground = plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let graze = bx((0.5, 1.0), (-0.3, 0.3), (-0.1, 0.1));
        assert_eq!(face_roots(&sphere, &ground, graze).map(|v| v.len()), None);
        let cut = bx((0.5, 0.9), (0.3, 0.9), (-0.1, 0.1));
        assert_eq!(
            face_roots(&sphere, &ground, cut).map(|v| v.len()),
            Some(2),
            "the control: the circle crosses two faces"
        );
    }

    /// **A touch on a box edge is no crossing.** The line `y = ½,
    /// x − z = 1` meets `[0, 1]³` only at `(1, ½, 0)`, on the edge where
    /// the faces `x = 1` and `z = 0` meet, from outside to outside. Each
    /// face's Krawczyk image straddles that edge, never inside a piece,
    /// and the rays of a fold across it turn both ways, so no fold is
    /// built: the walk resolves no count. Red under the face walk's
    /// depth cut dropping its piece, which would count none.
    #[test]
    fn a_touch_on_a_box_edge_resolves_no_count() {
        let p1 = plane(Point3::new(0.0, 0.5, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let n = Vec3::new(1.0, 0.0, -1.0);
        let p2 = plane(Point3::new(1.0, 0.0, 0.0), n / n.norm());
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        assert_eq!(face_roots(&p1, &p2, unit).map(|v| v.len()), None);
    }

    /// The line where the planes through `at` with normals `n1`, `n2`
    /// meet.
    fn line(at: Point3<f64>, n1: Vec3<f64>, n2: Vec3<f64>) -> (Surface<f64>, Surface<f64>) {
        (plane(at, n1 / n1.norm()), plane(at, n2 / n2.norm()))
    }

    /// Whether some root's box holds the point `p`.
    fn held(roots: &[Box3], p: Point3<f64>) -> bool {
        let pb = bx((p.x, p.x), (p.y, p.y), (p.z, p.z));
        roots.iter().any(|q| pb.contained_in(*q))
    }

    /// **A crossing on a box edge counts once.** The line through
    /// `(1, ½, 0)` along `(1, 0, −0.6)` passes from inside `[0, 1]³` to
    /// outside exactly across the edge where the faces `x = 1` and
    /// `z = 0` meet, and enters through the face `x = 0` at
    /// `(0, ½, 0.6)`: two crossings. Both faces' walks reach the edge
    /// solution, each through its fold. Red under the fold removed (no
    /// count) and under the two folds' isolations counted apart (three).
    #[test]
    fn a_crossing_on_a_box_edge_counts_once() {
        let at = Point3::new(1.0, 0.5, 0.0);
        let (p1, p2) = line(at, Vec3::new(0.6, 0.3, 1.0), Vec3::new(0.0, 1.0, 0.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let roots = face_roots(&p1, &p2, unit).expect("the walk resolves");
        assert_eq!(roots.len(), 2, "{roots:?}");
        assert!(held(&roots, at), "the edge's crossing: {roots:?}");
        // The same crossing in a box whose edge it is not: the control.
        let past = bx((0.0, 1.25), (0.0, 1.0), (-0.25, 1.0));
        assert_eq!(face_roots(&p1, &p2, past).map(|v| v.len()), Some(2));
    }

    /// **A crossing at a box corner counts once.** The line through the
    /// corner `(1, 1, 1)` of `[0, 1]³` along `(1, ½, ¼)` passes from
    /// inside to outside there and enters through the face `x = 0` at
    /// `(0, ½, ¾)`. Its planes hold no edge of the box. Three faces meet
    /// at the corner, so no face's piece and no fold across one edge
    /// holds it inside; the fold across the corner does. Red under the
    /// corner's fold removed.
    #[test]
    fn a_crossing_at_a_box_corner_counts_once() {
        let at = Point3::new(1.0, 1.0, 1.0);
        let (p1, p2) = line(at, Vec3::new(0.75, -1.0, -1.0), Vec3::new(0.25, -1.0, 1.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let roots = face_roots(&p1, &p2, unit).expect("the walk resolves");
        assert_eq!(roots.len(), 2, "{roots:?}");
        assert!(held(&roots, at), "the corner's crossing: {roots:?}");
    }

    /// Each face of `r` walked as [`face_roots`] walks it, every walk run
    /// to its end: the faces whose walk stalled, and the isolations the
    /// six walks found.
    fn face_walks(
        s1: &Surface<f64>,
        s2: &Surface<f64>,
        r: Box3,
    ) -> (Vec<(usize, bool)>, Vec<Isolated>) {
        let (mut stalled, mut found, mut pieces) = (Vec::new(), Vec::new(), EXIT_PIECES);
        for k in 0..3 {
            for hi in [false, true] {
                let c = super::end_of(side(r, k), hi);
                let mut walk = Walk {
                    found: &mut found,
                    folds: Some((r, hi)),
                    pieces: &mut pieces,
                };
                if face_walk(s1, s2, (with_side(r, k, pt(c)), k), &mut walk).is_none() {
                    stalled.push((k, hi));
                }
            }
        }
        (stalled, found)
    }

    /// **A touch at a box corner is no crossing, and the walk is what
    /// refuses it.** The line through the corner `(1, 1, 1)` along
    /// `(1, −½, ¼)` meets `[0, 1]³` there alone. The walk of each face
    /// at the corner stalls there, the other three resolve, and nothing
    /// is isolated: the refusal is the touch's, not [`distinct`]'s nor a
    /// stall elsewhere. Red under the depth cut dropping its piece, which
    /// counts none.
    #[test]
    fn a_touch_at_a_box_corner_resolves_no_count() {
        let at = Point3::new(1.0, 1.0, 1.0);
        let (p1, p2) = line(at, Vec3::new(0.5, 1.0, 0.0), Vec3::new(0.25, 0.0, -1.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        assert_eq!(face_roots(&p1, &p2, unit).map(|v| v.len()), None);
        let (stalled, found) = face_walks(&p1, &p2, unit);
        assert_eq!(
            stalled,
            [(0, true), (1, true), (2, true)],
            "the corner's faces stall"
        );
        assert!(found.is_empty(), "nothing is isolated: {:?}", found.len());
    }

    /// **A touch on a box edge is refused by the walk, its fold never
    /// built.** A line meets `[0, 1]³` only at `(0.965…, 0, 1)`, on the
    /// edge where `y = 0` and `z = 1` meet, from outside to outside: the
    /// two faces' walks stall there and isolate nothing. Built whatever
    /// its rays' turn, the fold there isolates the touch as a crossing,
    /// and the walk counts one. Red under that.
    #[test]
    fn a_touch_on_a_box_edge_builds_no_fold() {
        let at = Point3::new(0.965_319_687_710_463_3, 0.0, 1.0);
        let (p1, p2) = line(
            at,
            Vec3::new(0.946_553_718_310_116_3, 0.0, 0.606_163_589_833_764_5),
            Vec3::new(
                -0.059_273_499_840_820_64,
                -1.263_398_239_286_863_2,
                0.092_558_432_430_706_3,
            ),
        );
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        assert_eq!(face_roots(&p1, &p2, unit).map(|v| v.len()), None);
        let (stalled, found) = face_walks(&p1, &p2, unit);
        assert_eq!(stalled, [(1, false), (2, true)], "the edge's faces stall");
        assert!(found.is_empty(), "nothing is isolated: {:?}", found.len());
    }

    /// **A crossing on a box edge at a cut of the walk along that edge
    /// counts once.** The edge row's line moved to `y = 63/128`, where
    /// both faces at the edge are first cut along it
    /// ([`super::EXIT_CUT`]): no piece holds the crossing inside along
    /// the edge, and the fold, reaching past the piece along it, does.
    /// Red under the fold read only where the face's own image lies
    /// inside its piece along the edge.
    #[test]
    fn a_crossing_on_a_box_edge_at_a_cut_counts_once() {
        let at = Point3::new(1.0, 63.0 / 128.0, 0.0);
        let (p1, p2) = line(at, Vec3::new(0.6, 0.3, 1.0), Vec3::new(0.0, 1.0, 0.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let roots = face_roots(&p1, &p2, unit).expect("the walk resolves");
        assert_eq!(roots.len(), 2, "{roots:?}");
        assert!(held(&roots, at), "the edge's crossing: {roots:?}");
    }

    /// **A crossing a hair off a box edge counts once.** The circle where
    /// a plane meets a sphere crosses this box's boundary `10⁻¹²` inside
    /// the face `x = x₀` from its edge with `z = z₁`: the face's own walk
    /// isolates it, and so does the fold across the edge. The two
    /// enclosures must narrow until one lies in the other's region; read
    /// once more only, neither does, and the walk refuses. Red under one
    /// narrowing.
    #[test]
    fn a_crossing_a_hair_off_a_box_edge_counts_once() {
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(
                    -0.918_897_270_504_959_8,
                    -0.275_192_953_393_318_1,
                    0.468_744_340_132_535_6,
                ),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.607_750_161_987_758_4, geom_core::Tol::witness()),
        };
        let at = Point3::new(
            -0.659_920_618_287_284_4,
            -0.692_523_433_252_447_1,
            0.110_796_545_638_951_7,
        );
        let flat = plane(
            at,
            Vec3::new(
                -0.904_632_948_245_442_2,
                -0.317_956_740_042_988_8,
                -0.283_800_529_263_063_2,
            ),
        );
        let r = bx(
            (-0.659_920_618_288_284_4, -0.202_480_771_947_252_72),
            (-0.921_729_174_059_14, -0.592_168_730_257_350_2),
            (-0.400_987_045_795_792_36, 0.110_796_545_638_951_7),
        );
        let roots = face_roots(&flat, &sphere, r).expect("the walk resolves");
        assert_eq!(roots.len(), 2, "{roots:?}");
        assert!(held(&roots, at), "the crossing beside the edge: {roots:?}");
    }

    /// **Two isolations read neither one solution nor two refuse the
    /// walk.** Two pieces of one face, each proved to hold one solution,
    /// whose enclosures overlap and lie in neither piece: they may be one
    /// solution or two. Red under such a pair merged (one) or kept apart
    /// (two).
    #[test]
    fn two_isolations_read_neither_way_refuse_the_count() {
        let r = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let on = |root: Box3, piece: Box3| Isolated {
            root,
            narrowed: false,
            region: Region::Face(piece, Some((2, false))),
        };
        let a = || {
            on(
                bx((0.4, 0.55), (0.4, 0.6), (0.0, 0.0)),
                bx((0.0, 0.5), (0.0, 1.0), (0.0, 0.0)),
            )
        };
        let b = |x| {
            on(
                bx(x, (0.4, 0.6), (0.0, 0.0)),
                bx((0.5, 1.0), (0.0, 1.0), (0.0, 0.0)),
            )
        };
        assert_eq!(distinct(&[a(), b((0.45, 0.6))], r).map(|v| v.len()), None);
        assert_eq!(
            distinct(&[a(), b((0.45, 0.5))], r).map(|v| v.len()),
            Some(1),
            "the control: one enclosure in the other's piece is one solution"
        );
    }

    /// **A fold reads nothing off the box.** The edge row's line moved
    /// to `y = 1.001`, past the box `[0, 1]³`, crosses the line of its
    /// edge where `x = 1` and `z = 0` meet. A fold across that edge built
    /// about the piece `[0.9, 1] × [0.8, 0.99] × {0}` reaches past `y = 1`
    /// and holds that crossing, which is on no face of the box. Red under
    /// the fold read where its image leaves the box.
    #[test]
    fn a_fold_reads_nothing_off_the_box() {
        let at = Point3::new(1.0, 1.001, 0.0);
        let (p1, p2) = line(at, Vec3::new(0.6, 0.3, 1.0), Vec3::new(0.0, 1.0, 0.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let piece = bx((0.9, 1.0), (0.8, 0.99), (0.0, 0.0));
        let grads = [
            super::implicit_gradient_enclosure(&p1, piece),
            super::implicit_gradient_enclosure(&p2, piece),
        ];
        let f = fold::Fold::about(unit, &[(2, false), (0, true)], piece, grads)
            .expect("FIXTURE: the section crosses the edge's line simply");
        let w = f.about_piece(piece).expect("FIXTURE: the piece's reach");
        assert!(
            f.image(w).is_some_and(|x| x.y.hi() > 1.001),
            "FIXTURE: the fold reaches past the crossing"
        );
        assert!(
            f.read((&p1, &p2), unit, w).is_none(),
            "a crossing off the box was read"
        );
        let inside = bx((0.0, 1.0), (0.0, 1.25), (0.0, 1.0));
        assert!(
            matches!(f.read((&p1, &p2), inside, w), Some(fold::Read::One(..))),
            "the control: in a box holding it, the fold isolates it"
        );
    }

    /// **A fold holds only what lies on its cone.** A fold across the
    /// edge where `x = 1` and `z = 0` meet holds the point `(1, ½, 0)` on
    /// it, and not the point `(½, 0, ½)` of the face `y = 0`, which its
    /// plane also maps into the box read. Red under a fold holding what
    /// lies on a face off its cone.
    #[test]
    fn a_fold_holds_nothing_off_its_cone() {
        let at = Point3::new(1.0, 0.5, 0.0);
        let (p1, p2) = line(at, Vec3::new(0.6, 0.3, 1.0), Vec3::new(0.0, 1.0, 0.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let piece = bx((0.75, 1.0), (0.25, 0.75), (0.0, 0.0));
        let grads = [
            super::implicit_gradient_enclosure(&p1, piece),
            super::implicit_gradient_enclosure(&p2, piece),
        ];
        let f = fold::Fold::about(unit, &[(2, false), (0, true)], piece, grads)
            .expect("FIXTURE: the section crosses the edge simply");
        let w = [
            Interval::from_bounds(-10.0, 10.0),
            Interval::from_bounds(-10.0, 10.0),
        ];
        let on = bx((1.0, 1.0), (0.5, 0.5), (0.0, 0.0));
        assert!(
            f.holds(unit, w, on),
            "the control: the edge's point is held"
        );
        let off = bx((0.5, 0.5), (0.0, 0.0), (0.5, 0.5));
        assert!(
            f.over(off).iter().all(|i| -10.0 < i.lo() && i.hi() < 10.0),
            "FIXTURE: the off-cone point maps inside the box read"
        );
        assert!(!f.holds(unit, w, off), "a point off the cone was held");
    }

    /// **A crossing on a cut of the walk counts once.** In the plane
    /// `y = 0.3`, the cylinder about `y` through `(0.6, ·, 0.1)` of
    /// radius `√(0.1078125² + 0.1²)` crosses the face `z = 0` of
    /// `[0, 1]³` at `x = 63/128`, where the face's first cut falls
    /// ([`super::EXIT_CUT`]), and at `x = 0.7078125`. Neither piece
    /// beside the cut holds the first strictly inside, at any depth; the
    /// piece grown across the cut at the last depth does. Red under that
    /// read removed (no count), and under the two pieces' isolations
    /// counted apart (three).
    #[test]
    fn a_crossing_on_a_cut_of_the_walk_counts_once() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.6, 0.0, 0.1),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(0.107_812_5_f64.hypot(0.1), geom_core::Tol::witness()),
        };
        let p = plane(Point3::new(0.0, 0.3, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let unit = bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        assert_eq!(
            63.0 / 128.0,
            super::EXIT_CUT,
            "FIXTURE: the face's first cut"
        );
        let roots = face_roots(&p, &cylinder, unit).expect("the walk resolves");
        assert_eq!(roots.len(), 2, "{roots:?}");
    }

    /// **Consecutive ℝ³ boxes must share their piece.** The circle of
    /// radius 1 at `z = √8` where a unit cylinder meets a radius-3 sphere,
    /// cut by the slab `x ≤ cos 5°, y ≤ sin 11°` into a long arc and a
    /// short one (5° to 11°). Two overlapping boxes each hold one arc's
    /// piece, two boundary solutions each, and no solution of either lies
    /// in the other. Red under the ℝ³ link forced true.
    #[test]
    fn two_boxes_on_two_arcs_do_not_link() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(3.0, geom_core::Tol::witness()),
        };
        let z0 = 8.0f64.sqrt();
        let slab = bx(
            (-3.0, 5.0f64.to_radians().cos()),
            (-3.0, 11.0f64.to_radians().sin()),
            (z0 - 1.0, z0 + 1.0),
        );
        let long = bx((0.9, 1.1), (-0.25, -0.05), (z0 - 0.1, z0 + 0.1));
        let short = bx((0.9, 1.1), (-0.06, 0.3), (z0 - 0.1, z0 + 0.1));
        for b in [long, short] {
            assert_eq!(
                face_roots(&cylinder, &sphere, b.intersection(slab).unwrap()).map(|v| v.len()),
                Some(2),
                "FIXTURE: each box holds one arc's piece"
            );
        }
        assert_eq!(
            one_arc_r3(
                &cylinder,
                &sphere,
                (&[long, short], Some(slab)),
                [ChainEnd::At(long, 1), ChainEnd::At(short, 1)],
                1e-9
            ),
            Err(Shortfall::Unlinked)
        );
    }

    /// **A link that only narrowed enclosures show is shown by the crossings
    /// that meet the other box.** Three pairs of consecutive boxes on a
    /// section, of which neither holds a crossing of the other as the walk
    /// found it: the crossing isolated on a face, on a fold, and on a fold
    /// read over a box that its first image does not halve, whose narrowing
    /// has to start from that image. The crossings that meet the other box,
    /// narrowed, are those that narrowing every one gives, one lies in it, and
    /// the two boxes link. Red under the narrowing left out, and under a
    /// fold's begun again from the box it was read over.
    #[test]
    fn a_link_shown_only_by_narrowing_is_shown_by_what_meets_the_other_box() {
        let tol = geom_core::Tol::witness();
        let frame =
            |at: [f64; 3], axis, u| geom::Frame::new(Point3::new(at[0], at[1], at[2]), axis, u);
        let ball = Surface::Sphere {
            frame: frame([0.0; 3], Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol),
        };
        let flat = Surface::Plane {
            frame: frame([0.18, 0.0, 0.24], Vec3::new(0.6, 0.0, 0.8), Vec3::unit_y()),
        };
        let upright = Surface::Torus {
            frame: frame(
                [
                    0.646_489_397_453_756_9,
                    -0.116_357_259_199_267_43,
                    0.737_245_710_221_507_4,
                ],
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(1.770_388_556_111_420_8, 0.459_171_932_087_832_9, tol),
        };
        let lying = Surface::Torus {
            frame: frame(
                [
                    -0.519_256_202_977_613_3,
                    2.414_983_782_666_839,
                    0.057_824_335_241_783_986,
                ],
                Vec3::unit_x(),
                Vec3::unit_y(),
            ),
            ring: geom::RingTorus::fixture(1.394_443_189_955_536, 0.453_521_492_091_311_8, tol),
        };
        let (round, rings) = ((&ball, &flat), (&upright, &lying));
        for (what, s, on_fold, from, to) in [
            (
                "a face",
                round,
                false,
                bx(
                    (0.941_739_508_105_741_1, 0.942_189_817_163_315_6),
                    (0.047_871_655_153_175_596, 0.057_999_328_052_222_18),
                    (-0.331_642_379_046_482_75, -0.331_304_625_408_484_3),
                ),
                bx(
                    (0.941_203_084_967_953_4, 0.941_739_535_056_660_2),
                    (0.057_999_300_191_837_87, 0.068_120_426_515_941_68),
                    (-0.331_304_640_757_603_4, -0.330_902_298_996_557_2),
                ),
            ),
            (
                "a fold",
                round,
                true,
                bx(
                    (-0.557_765_568_579_090_7, -0.554_160_756_675_626),
                    (-0.260_428_303_499_258_83, -0.243_999_942_300_075_88),
                    (0.790_620_395_817_578_3, 0.793_324_132_117_503_6),
                ),
                bx(
                    (-0.561_133_284_116_790_5, -0.557_763_596_572_725),
                    (-0.244_000_476_108_531_9, -0.227_493_804_985_287_87),
                    (0.793_323_389_685_039_2, 0.795_850_597_933_069_7),
                ),
            ),
            (
                "a fold that stalls",
                rings,
                true,
                bx(
                    (-0.461_988_965_506_342_16, -0.365_641_112_174_172_6),
                    (0.642_382_189_705_165_9, 0.717_851_248_052_949_1),
                    (0.568_473_408_271_830_7, 0.717_696_237_289_914_5),
                ),
                bx(
                    (-0.366_137_677_525_133_1, -0.302_666_695_553_392_6),
                    (0.716_891_367_294_167_5, 0.816_165_177_022_579_6),
                    (0.716_962_812_814_306, 0.869_316_048_864_595),
                ),
            ),
        ] {
            let lies = |c: &Crossings, b: Box3| c.roots.iter().any(|q| q.contained_in(b));
            let found = |b| Crossings::of(s, b).expect("the walk resolves");
            assert!(
                !lies(&found(from), to) && !lies(&found(to), from),
                "FIXTURE, {what}: no crossing as found shows the link"
            );
            let (mut asked, mut every) = (found(from), found(from));
            assert!(
                (asked
                    .found
                    .iter()
                    .filter(|i| !i.root.definitely_disjoint(to)))
                .all(|i| matches!(i.region, Region::Fold { .. }) == on_fold),
                "FIXTURE, {what}: how the crossing was isolated"
            );
            asked.narrow_in(s, to);
            every.narrow_in(s, from);
            let near = |c: &Crossings| {
                let near = c.roots.iter().filter(|q| !q.definitely_disjoint(to));
                format!("{:?}", near.collect::<Vec<_>>())
            };
            assert_eq!(near(&asked), near(&every), "{what}: narrowed alike");
            assert!(lies(&asked, to), "{what}: narrowed, it shows the link");
            // The chain between the slices through the boxes' middles.
            let end = |b: Box3| {
                let along = super::dominant_axis([b.x, b.y, b.z].map(super::extent));
                ChainEnd::At(Box3::point_of(b.center()), along)
            };
            let ends = [end(from), end(to)];
            assert_eq!(
                one_arc_r3(s.0, s.1, (&[from, to], None), ends, 1e-9),
                Ok(()),
                "{what}: the boxes link"
            );
        }
    }

    /// The unit circle of `two_boxes_on_two_arcs_do_not_link` in eight
    /// boxes of an eighth of a turn from angle zero, whose first and last
    /// boxes run `past` metres beyond `y = 0`, or stop short of it where
    /// `past` is negative.
    fn eight_box_circle() -> (Surface<f64>, Surface<f64>, impl Fn(f64) -> Vec<Box3>) {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(3.0, geom_core::Tol::witness()),
        };
        let z0 = 8.0f64.sqrt();
        let chain = move |past: f64| -> Vec<Box3> {
            let (n, pad) = (8, 0.02);
            (0..n)
                .map(|k| {
                    let at = |k: i32| (f64::from(k) * core::f64::consts::FRAC_PI_4).sin_cos();
                    let ((s0, c0), (s1, c1)) = (at(k), at(k + 1));
                    let mut y = (s0.min(s1) - pad, s0.max(s1) + pad);
                    if k == 0 {
                        y.0 = -past;
                    }
                    if k == n - 1 {
                        y.1 = past;
                    }
                    let x = (c0.min(c1) - pad, c0.max(c1) + pad);
                    bx(x, y, (z0 - pad, z0 + pad))
                })
                .collect()
        };
        (cylinder, sphere, chain)
    }

    /// **Half a turn of a closed circle is not the circle**
    /// ([`one_arc_r3`]). The first four boxes link, and the last one's
    /// slice across the end's axis holds the circle's far side, so both
    /// ends read reached. Only the closing link refuses the chain.
    #[test]
    fn half_of_a_closed_circles_chain_is_refused() {
        let (cylinder, sphere, chain) = eight_box_circle();
        let end = ChainEnd::At(Box3::point_of(Point3::new(1.0, 0.0, 8.0f64.sqrt())), 1);
        assert_eq!(
            one_arc_r3(
                &cylinder,
                &sphere,
                (&chain(0.02)[..4], None),
                [end, end],
                1e-9,
            ),
            Err(Shortfall::Unlinked)
        );
    }

    /// **The closing link asks a closed chain alone, and holds where the
    /// ends overlap** ([`one_arc_r3`], on [`eight_box_circle`]). Where the
    /// ends stop `10⁻¹⁰` m short of `y = 0` on either side, a carrier that
    /// stops there too is not asked for it, and a closed one is refused by
    /// it.
    #[test]
    fn a_closed_chains_last_box_links_to_its_first() {
        let (cylinder, sphere, chain) = eight_box_circle();
        let z0 = 8.0f64.sqrt();
        let read = |past: f64, closed: bool| {
            let end = |y: f64| ChainEnd::At(Box3::point_of(Point3::new(1.0, y, z0)), 1);
            let short = if closed { 0.0 } else { 1e-10 };
            one_arc_r3(
                &cylinder,
                &sphere,
                (&chain(past), None),
                [end(short), end(-short)],
                1e-9,
            )
        };
        assert_eq!(read(0.02, true), Ok(()), "overlapping, closed");
        assert_eq!(read(0.02, false), Ok(()), "overlapping, open");
        assert_eq!(read(-1e-10, false), Ok(()), "apart, open");
        assert_eq!(
            read(-1e-10, true),
            Err(Shortfall::Unlinked),
            "apart, closed"
        );
    }

    /// **Krawczyk accepts only an image strictly inside its piece.** The
    /// planes `x = ½` and `y = ¼` meet in a line along `z`; over the face
    /// piece `[½, 1] × [0, 1] × {0}` every reading is exact, and the image
    /// is the point `(½, ¼)` on the piece's edge. Closed containment
    /// proves a solution exists, not that it is the piece's alone: the
    /// neighbouring piece would claim it too. Red under a non-strict
    /// acceptance.
    #[test]
    fn krawczyk_does_not_accept_an_image_on_its_pieces_edge() {
        let p1 = plane(Point3::new(0.5, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
        let p2 = plane(Point3::new(0.0, 0.25, 0.0), Vec3::new(0.0, 1.0, 0.0));
        let piece = bx((0.5, 1.0), (0.0, 1.0), (0.0, 0.0));
        assert!(
            krawczyk(&p1, &p2, piece, (0, 1)).is_none(),
            "an image on the piece's edge was accepted"
        );
        let inside = bx((0.25, 1.0), (0.0, 1.0), (0.0, 0.0));
        assert!(
            matches!(krawczyk(&p1, &p2, inside, (0, 1)), Some(Krawczyk::One(_))),
            "the control: a piece holding the solution inside accepts it"
        );
    }

    /// A wall of degree 1 in `u` with a knot at `u = ½`, so `C0` across
    /// it, and biquadratic `y`: `z = g + h` from the Bernstein ordinates
    /// of each.
    fn kinked(g: [f64; 3], h: [f64; 3]) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|i| {
                Point3::new(
                    0.5 * f64::from(i / 3),
                    0.5 * f64::from(i % 3),
                    g[(i / 3) as usize] + h[(i % 3) as usize],
                )
            })
            .collect();
        NurbsSurface::new(ku, kv, control, vec![1.0; 9]).unwrap()
    }

    /// **A kink that dips through an edge hides two crossings.** On a
    /// `C0` wall, `z = 0.1·|x − ½| − δ − (y − 0.2)` meets the edge
    /// `y = 0.2` of `[0, 1] × [0.2, 1]` twice, `20δ` apart about the kink.
    /// At δ = 1e-14 the piece holding both is unresolved at the depth
    /// cut, well under the piece cap since the kink's slopes are ±0.1,
    /// and the walk refuses. Red under the edge walk's depth cut
    /// dropping its piece, which counts the boundary's other two zeros
    /// as one arc's ends. (The verifier's fixture.)
    #[test]
    fn a_kink_dipping_through_an_edge_resolves_no_count() {
        let delta = 1e-14;
        let wall = kinked([0.05 - delta, -delta, 0.05 - delta], [0.2, -0.3, -0.8]);
        let boxes = NurbsBoxes::new(&wall);
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.0, 1.0), (0.2, 1.0))),
            None
        );
    }

    /// **A kink touching an edge is no crossing.** The same `C0` wall
    /// with `z = 0.1·|x − ½| + (y − 0.2)(0.6 − y)` touches the edge
    /// `y = 0.2` at the kink from above. Red under the edge walk's depth
    /// cut dropping its piece. (The verifier's fixture.)
    #[test]
    fn a_kink_touching_an_edge_resolves_no_count() {
        let wall = kinked([0.05, 0.0, 0.05], [-0.12, 0.28, -0.32]);
        let boxes = NurbsBoxes::new(&wall);
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.0, 1.0), (0.1, 1.0))),
            Some(4),
            "the control: the edge below cuts the V twice, the arc twice"
        );
        assert_eq!(
            boundary_zeros(&boxes, &ground(), rect((0.0, 1.0), (0.2, 1.0))),
            None
        );
    }

    /// A wall `z = k·x + h(y)` over `[0, 1]²`, `(u, v) = (x, y)`, linear
    /// in `u` and in `v` a quadratic B-spline on the knots
    /// `0, 0, 0, ½, ¾, 1, 1, 1` with coefficients `h` (its Greville
    /// abscissae carry `y = v`).
    fn knotted(k: f64, h: [f64; 5]) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
        let ys = [0.0, 0.25, 0.625, 0.875, 1.0];
        let control = (0..10)
            .map(|i| {
                let x = f64::from(i / 5);
                Point3::new(x, ys[(i % 5) as usize], k * x + h[(i % 5) as usize])
            })
            .collect();
        NurbsSurface::new(ku, kv, control, vec![1.0; 10]).unwrap()
    }

    /// `z = k·x + h(y)` over `[0, 1]²`, `h` over `m` C0 quadratic spans
    /// of `y` with Bernstein coefficients `(P, −N, P)` on each: along the
    /// side `u = 0`, `φ = h ≥ (P − N)/2 > 0`, though every span's hull
    /// holds `−N`.
    fn loose_wall(k: f64, m: u32, (p, n): (f64, f64)) -> NurbsSurface<f64> {
        let mut kv = vec![0.0, 0.0, 0.0];
        for i in 1..m {
            let t = f64::from(i) / f64::from(m);
            kv.extend([t, t]);
        }
        kv.extend([1.0, 1.0, 1.0]);
        let rows = 2 * m + 1;
        let control = (0..2 * rows)
            .map(|i| {
                let (x, j) = (f64::from(i / rows), i % rows);
                let h = if j % 2 == 0 { p } else { -n };
                Point3::new(x, f64::from(j) / f64::from(rows - 1), k * x + h)
            })
            .collect();
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(kv, 2).unwrap(),
            control,
            vec![1.0; 2 * rows as usize],
        )
        .unwrap()
    }

    /// A window's hull for a carrier along the line `u = at`, over `r`.
    fn on_line(at: f64, r: UvRect) -> UvRect {
        rect((at, at), r.v)
    }

    /// **A carrier on a side within ε is that side's piece, whatever `φ`'s
    /// sign on it.** On [`loose_wall`], ε = 10⁻⁹, `φ` is positive all along
    /// the side `u = 0`, though every span's hull straddles zero. Where the
    /// wall rises inward no zero stands beside the side, and where it falls
    /// one runs all along it; either way a window beside the side is the
    /// side's. Red under an arm that reads the side's sign.
    #[test]
    fn a_window_on_a_side_whose_hull_is_loose_holds_the_sides_piece() {
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        for (k, m, pn) in [
            (10.0, 64, (0.6e-9, 0.2e-9)),
            (-10.0, 64, (0.6e-9, 0.2e-9)),
            (100.0, 256, (0.9e-9, 0.5e-9)),
            (-100.0, 256, (0.9e-9, 0.5e-9)),
        ] {
            let wall = loose_wall(k, m, pn);
            let boxes = NurbsBoxes::new(&wall);
            let readers = super::side_readers(&boxes, &ground());
            let side = super::SIDES[0];
            assert_eq!((side.fixed, side.end), (ChartAxis::U, super::ChartEnd::Low));
            for r in [rect((0.0, 0.01), (0.25, 0.5)), rect((0.0, 0.2), whole.v)] {
                let held = (r, on_line(0.0, r));
                assert_eq!(
                    super::side_piece(&boxes, &ground(), (whole, &readers), held, band()),
                    Some(side),
                    "k {k}, m {m}: the window {r:?}"
                );
            }
        }
    }

    /// A polyline pcurve through `pts`, one span per segment.
    fn polyline(pts: &[(f64, f64)]) -> NurbsCurve2<f64> {
        let n = pts.len() - 1;
        let mut knots = vec![0.0];
        knots.extend((0..=n).map(|k| k as f64 / n as f64));
        knots.push(1.0);
        NurbsCurve2::new(
            KnotVector::clamped(knots, 1).unwrap(),
            pts.iter().map(|&(u, v)| Point2::new(u, v)).collect(),
            vec![1.0; n + 1],
        )
        .unwrap()
    }

    /// Each span's window at `pad` with its own `e⊥`.
    fn spans(
        pc: &NurbsCurve2<f64>,
        pts: &[(f64, f64)],
        pad: f64,
    ) -> Vec<(super::ChartWindow, (f64, f64))> {
        let windows = chart_tube(
            pc,
            (pad, pad),
            [None, None],
            super::super::certify::ChartLayout::Runs,
        )
        .unwrap();
        // One window per segment: a pad that let spans hull would pair
        // a run with its first segment's direction.
        assert_eq!(
            windows.len(),
            pts.len() - 1,
            "a window per segment at this pad"
        );
        windows
            .into_iter()
            .zip(pts.windows(2))
            .map(|(w, p)| {
                let (tx, ty) = (p[1].0 - p[0].0, p[1].1 - p[0].1);
                let n = tx.hypot(ty);
                (w, (-ty / n, tx / n))
            })
            .collect()
    }

    /// A coarse run band, so a unit-scale wall reads a side within it.
    fn coarse() -> Band {
        Band::new(1e-3, 1e-2).unwrap()
    }

    /// **A window on a side within ε of the plane holds the side's piece.**
    /// `z = x` meets `z = 0` in the side `u = 0` itself: along it `φ` is
    /// zero, so no boundary zero is simple, and the walk resolves no
    /// count. The side cover holds: every zero of a window on that side
    /// lies on it. Red under the side-cover arm removed (the walk's
    /// `Undecided` then speaks).
    #[test]
    fn a_window_on_a_side_within_eps_of_the_plane_holds_the_sides_piece() {
        let wall = knotted(1.0, [0.0; 5]);
        let boxes = NurbsBoxes::new(&wall);
        let pts = [(0.0, 0.0), (0.0, 0.5), (0.0, 1.0)];
        let pc = polyline(&pts);
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        let ws = spans(&pc, &pts, 0.01);
        for (w, _) in &ws {
            let r = super::meet(w.rect, whole).unwrap();
            assert_eq!(
                boundary_zeros(&boxes, &ground(), r),
                None,
                "FIXTURE: window {r:?}'s boundary walk resolves no count"
            );
        }
        assert_eq!(
            one_arc(
                &boxes,
                &ground(),
                (whole, coarse()),
                &pc,
                &ws,
                ends_on(&wall, &pc)
            ),
            Ok(())
        );
    }

    /// The locus `x = −h(y)` of [`knotted`] at `k = 1` runs along the side
    /// `u = 0` for `y ≤ ½` and, for the `h` given, leaves it: the pcurve
    /// along that side to its knot at `y = 0.55`, then to `(0.3, 1)`
    /// where `h(1) = −0.3` puts the locus. The lower window is the
    /// side's (its stretch within ε, ε = 10⁻³), the upper a crossing
    /// window.
    fn side_then_crossing(h: [f64; 5]) -> Result<(), Shortfall> {
        let wall = knotted(1.0, h);
        let boxes = NurbsBoxes::new(&wall);
        let pts = [(0.0, 0.0), (0.0, 0.55), (0.3, 1.0)];
        let pc = polyline(&pts);
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        let ws = spans(&pc, &pts, 0.01);
        let r: Vec<UvRect> = ws
            .iter()
            .map(|(w, _)| super::meet(w.rect, whole).unwrap())
            .collect();
        let readers = super::side_readers(&boxes, &ground());
        if h[3] < 0.0 {
            assert_eq!(
                super::piece(
                    &boxes,
                    &ground(),
                    (whole, &readers),
                    (r[0], ws[0].0.hull),
                    coarse()
                ),
                Ok(super::Piece::Side(super::SIDES[0])),
                "FIXTURE: the lower window is the side's"
            );
            assert_eq!(
                super::piece(
                    &boxes,
                    &ground(),
                    (whole, &readers),
                    (r[1], ws[1].0.hull),
                    coarse()
                ),
                Ok(super::Piece::Crossing),
                "FIXTURE: the upper window is a crossing window"
            );
        }
        one_arc(
            &boxes,
            &ground(),
            (whole, coarse()),
            &pc,
            &ws,
            ends_on(&wall, &pc),
        )
    }

    /// **A side's window and a crossing window link through a solution
    /// they share.** With `h ≤ 0` the locus leaves the side inward and
    /// runs on to `(0.3, 1)`: one arc, and the slice through the shared
    /// knot holds a zero in the overlap. Where `h` rises above zero past
    /// `y = ½` the locus leaves the domain there and comes back through
    /// the side near `y = 0.8`: the lower window's stretch stands past ε
    /// of the plane beyond `y = ½`, so it holds no side's piece, and the
    /// chain refuses.
    #[test]
    fn a_sides_window_and_a_crossing_window_link_through_a_shared_solution() {
        assert_eq!(side_then_crossing([0.0, 0.0, 0.0, -0.01, -0.3]), Ok(()));
        assert!(side_then_crossing([0.0, 0.0, 0.0, 0.01, -0.3]).is_err());
    }

    /// **Stretches of a side within ε link and reach an end whatever its
    /// sign; a side's window links to no arc it holds no zero of.**
    /// `z = x + ½ε`, ε = 10⁻³: along the side `u = 0` the plane distance
    /// is `½ε > 0`, decided Zero (D4), and the wall rises away from the
    /// plane inward, so no slice holds a zero. Two stretches of the side
    /// link, and the side's piece reaches an end on the side; a side's
    /// stretch linked to an arc, either way, and two stretches of
    /// different sides linked refuse, and so does an end off the window's
    /// stretch. Red under a stretch within ε refused by its sign, and
    /// under the side-to-arc link forced.
    #[test]
    fn a_side_within_eps_links_and_reaches_an_end_whatever_its_sign() {
        let wall = knotted(1.0, [5e-4; 5]);
        let boxes = NurbsBoxes::new(&wall);
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        let readers = super::side_readers(&boxes, &ground());
        let (u_low, v_low) = (super::SIDES[0], super::SIDES[2]);
        assert_eq!((u_low.fixed, v_low.fixed), (ChartAxis::U, ChartAxis::V));
        let overlap = rect((0.0, 0.1), (0.4, 0.6));
        let (p, e) = ((0.05, 0.5), (1.0, 0.0));
        let link = |a, b| {
            super::link(
                &boxes,
                &ground(),
                (whole, &readers, 1e-3),
                (a, b),
                overlap,
                (p, e),
            )
        };
        let (side, other, arc) = (
            super::Piece::Side(u_low),
            super::Piece::Side(v_low),
            super::Piece::Crossing,
        );
        assert_eq!(link(side, arc), Err(Shortfall::Unlinked));
        assert_eq!(link(arc, side), Err(Shortfall::Unlinked));
        assert_eq!(link(side, side), Ok(()));
        assert_eq!(link(side, other), Err(Shortfall::Unlinked));
        let end = |q: (f64, f64)| {
            super::reaches_end(
                &boxes,
                &ground(),
                (&readers, 1e-3),
                (side, overlap),
                q,
                super::CarrierEnd {
                    e: (1.0, 0.0),
                    at: Box3 {
                        x: pt(0.0),
                        y: pt(q.1),
                        z: pt(0.0),
                    },
                },
            )
        };
        assert_eq!(end((0.05, 0.5)), Ok(()), "an end on the side");
        let flush = knotted(1.0, [0.0; 5]);
        let fb = NurbsBoxes::new(&flush);
        let fr = super::side_readers(&fb, &ground());
        assert_eq!(
            super::link(
                &fb,
                &ground(),
                (whole, &fr, 1e-3),
                (side, side),
                overlap,
                (p, e)
            ),
            Ok(()),
            "the control: a flush side's stretches link"
        );
        assert_eq!(
            super::reaches_end(
                &fb,
                &ground(),
                (&fr, 1e-3),
                (side, overlap),
                (0.05, 0.5),
                super::CarrierEnd {
                    e: (1.0, 0.0),
                    at: Box3 {
                        x: pt(0.0),
                        y: pt(0.5),
                        z: pt(0.0),
                    },
                },
            ),
            Ok(()),
            "the control: a flush side's piece reaches an end on it"
        );
        assert_eq!(
            super::reaches_end(
                &fb,
                &ground(),
                (&fr, 1e-3),
                (side, overlap),
                (0.0, 0.7),
                super::CarrierEnd {
                    e: (1.0, 0.0),
                    at: Box3 {
                        x: pt(0.0),
                        y: pt(0.7),
                        z: pt(0.0),
                    },
                },
            ),
            Err(Shortfall::Short),
            "an end past the window's stretch of the side"
        );
    }

    /// **An arc's end on the wall's side is placed within ε at a shallow
    /// crossing**: on the nearly osculating pair, whose section leaves the
    /// wall's side `u = 0` where `φ` slopes at about 2.4e-3 a metre, ends
    /// on that side read against ε 1e-12 (`φ` in intervals there is wider
    /// than its change over ε). Toward one end of the side the nearest
    /// point of the section is on the side, so an end 0.9 ε off is placed
    /// and one 1.1 ε off is read far. Toward the other it is the foot of
    /// the perpendicular, 0.976 of the way along the side, so an end
    /// 1.01 ε along it is placed too.
    ///
    /// Red against `φ` at a point read in intervals alone (nothing is
    /// placed), and against the points read across the arc dropped (the
    /// 1.01 ε end is not placed).
    #[test]
    fn an_end_on_a_side_is_placed_within_eps_at_a_shallow_crossing() {
        use super::Near;
        let (wall, ball) = crate::ssi::enclose::tests::nearly_osculating();
        let form = super::super::residual::ImplicitForm::of(&ball).expect("a sphere has a form");
        let (boxes, phi) = (NurbsBoxes::new(&wall), ChartPhi(&form));
        let sign_at = |v: f64| super::sign_at(&boxes, phi, (0.0, v));
        // The side's crossing, `φ` falling along it.
        let (mut lo, mut hi) = (0.15, 0.17);
        assert_eq!((sign_at(lo), sign_at(hi)), (Some(true), Some(false)));
        while hi - lo > 1e-16 {
            let mid = 0.5 * (lo + hi);
            match sign_at(mid) {
                Some(true) => lo = mid,
                Some(false) => hi = mid,
                None => break,
            }
        }
        let (root, eps) = (0.5 * (lo + hi), 1e-12);
        let speed = wall.ders(0.0, root).dv.norm();
        let near = |along: f64| {
            let q = (0.0, root + along * eps / speed);
            let p = wall.eval(q.0, q.1);
            let at = bx((p.x, p.x), (p.y, p.y), (p.z, p.z));
            super::near_end(&boxes, phi, q, rect((0.0, 0.1), (0.1, 0.2)), (at, eps))
        };
        for (along, want) in [
            (0.0, Near::Found),
            (-0.9, Near::Found),
            (-1.1, Near::Far),
            (0.9, Near::Found),
            (1.01, Near::Found),
            (1.1, Near::Far),
        ] {
            assert_eq!(near(along), want, "{along} ε along the side");
        }
    }

    /// **An end whose wall is not known to within ε is read neither way.**
    /// `z = x − 0.4`, its heights known to a thousandth, over `z = 0`: at an
    /// end on the crossing no point within ε = 1e-6 has a sign, so the end
    /// is [`Near::Unknown`](super::Near), and with the heights known it is
    /// placed. Red against an unread point passed over.
    #[test]
    fn an_end_no_point_about_which_is_signed_is_unread() {
        use super::Near;
        let ground = ground();
        let near = |slack: f64| {
            let wall = known_to(&biq([-0.4, 0.1, 0.6], [0.0; 3]), slack);
            super::near_end(
                &NurbsBoxes::new(&wall),
                ChartPhi(&ground),
                (0.4, 0.5),
                rect((0.0, 1.0), (0.0, 1.0)),
                (bx((0.4, 0.4), (0.5, 0.5), (0.0, 0.0)), 1e-6),
            )
        };
        assert_eq!(near(0.0), Near::Found);
        assert_eq!(near(1e-3), Near::Unknown);
    }

    /// The wall whose height over `z = 0` is `s(x − root)(x − touch)²/64`
    /// along the chord from `x = 0` to `x = 1`: a cubic that crosses at
    /// `root` and touches at `touch`.
    fn crosses_and_touches(root: f64, touch: f64, s: f64) -> NurbsSurface<f64> {
        // Its power coefficients, each a multiple of three.
        let c = [
            -root * touch * touch,
            touch * touch + 2.0 * root * touch,
            -(root + 2.0 * touch),
            1.0,
        ]
        .map(|c| s * c / 64.0);
        let bern = [
            c[0],
            c[0] + c[1] / 3.0,
            c[0] + 2.0 * c[1] / 3.0 + c[2] / 3.0,
            c[0] + c[1] + c[2] + c[3],
        ];
        let cubic = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let line = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = (0..8)
            .map(|i| {
                Point3::new(
                    f64::from(i / 2) / 3.0,
                    f64::from(i % 2),
                    bern[i as usize / 2],
                )
            })
            .collect();
        NurbsSurface::new(cubic, line, control, vec![1.0; 8]).unwrap()
    }

    /// **A sign change below an unsigned stretch is the one kept.** Along the
    /// chord from `x = 0` to `x = 1` the wall stands at
    /// `−(3/64)(x − 1/16)(x − 63/128)²` over `z = 0`: it crosses at `1/16`,
    /// and touches at the chord's first cut, which so has no sign. The next
    /// cut, at 0.24, is signed as the far end is, so the crossing is below
    /// it. An end at the touch with ε 0.3 is farther than ε from the
    /// crossing, and reads [`Near::Far`](super::Near): the touch carries no
    /// sign change. Red against the chord kept above the lower cut in place
    /// of below it, which closes on a stretch of one sign and answers
    /// `Found`.
    #[test]
    fn a_sign_change_below_an_unsigned_stretch_is_kept() {
        use super::{EXIT_CUT, Near};
        let (root, touch) = (1.0 / 16.0, EXIT_CUT);
        let wall = crosses_and_touches(root, touch, -3.0);
        let boxes = NurbsBoxes::new(&wall);
        let ground = ground();
        let phi = ChartPhi(&ground);
        let sign_at = |u: f64| super::sign_at(&boxes, phi, (u, 0.5));
        assert_eq!(
            [0.0, touch * touch, touch, 1.0].map(sign_at),
            [Some(true), Some(false), None, Some(false)],
            "FIXTURE: the chord's signs"
        );
        let at = bx((touch, touch), (0.5, 0.5), (0.0, 0.0));
        let near = |eps| super::crossing_near(&boxes, phi, [(0.0, 0.5), (1.0, 0.5)], (at, eps));
        assert_eq!(near(0.3), Near::Far);
        // The control: the crossing itself within ε.
        assert_eq!(near(0.45), Near::Found);
    }

    /// **And one above it, above.** The wall crosses at `15/16`, past the
    /// touch at the chord's first cut, and the next cut above, at 0.74, is
    /// signed as the near end is. The cut is nearer the end at the touch
    /// than the crossing is, by an ε of 0.35 that parts them. Red against
    /// the chord kept below the upper cut, which closes on that cut and
    /// answers `Found`.
    #[test]
    fn a_sign_change_above_an_unsigned_stretch_is_kept() {
        use super::{EXIT_CUT, Near};
        let (root, touch) = (15.0 / 16.0, EXIT_CUT);
        let wall = crosses_and_touches(root, touch, 3.0);
        let boxes = NurbsBoxes::new(&wall);
        let ground = ground();
        let phi = ChartPhi(&ground);
        let sign_at = |u: f64| super::sign_at(&boxes, phi, (u, 0.5));
        let above = 1.0 - touch * (1.0 - touch);
        assert_eq!(
            [0.0, touch * touch, touch, above, 1.0].map(sign_at),
            [Some(false), Some(false), None, Some(false), Some(true)],
            "FIXTURE: the chord's signs"
        );
        let at = bx((touch, touch), (0.5, 0.5), (0.0, 0.0));
        let near = |eps| super::crossing_near(&boxes, phi, [(0.0, 0.5), (1.0, 0.5)], (at, eps));
        assert_eq!(near(0.35), Near::Far);
        assert_eq!(near(0.5), Near::Found);
    }

    /// **An end in a stretch of no sign is placed where the stretch is
    /// within ε of it, and a stretch reaching past ε is unread.** The wall
    /// is `z = x − c`, `c` the chord's first cut, its heights known to a
    /// hundredth, so no point within a hundredth of `c` has a sign. An end
    /// at `c` is placed at an ε of 0.05 and unread at 0.005. An end at 0.3
    /// with an ε of 0.02 is unread too: the stretch is past ε, and is not
    /// cut further to learn that the crossing is. Red against either end of
    /// the stretch left where its next cut has no sign, and against the
    /// stretch cut on past ε, which reads the last end as `Far`.
    #[test]
    fn an_end_in_an_unsigned_stretch_is_placed_by_the_stretchs_reach() {
        use super::{EXIT_CUT, Near};
        let ground = ground();
        let phi = ChartPhi(&ground);
        let wall = known_to(&biq([0.0, 0.5, 1.0].map(|x| x - EXIT_CUT), [0.0; 3]), 0.01);
        let boxes = NurbsBoxes::new(&wall);
        let near = |x: f64, eps| {
            let at = bx((x, x), (0.5, 0.5), (0.0, 0.0));
            super::crossing_near(&boxes, phi, [(0.0, 0.5), (1.0, 0.5)], (at, eps))
        };
        assert_eq!(near(EXIT_CUT, 0.05), Near::Found);
        assert_eq!(near(EXIT_CUT, 0.005), Near::Unknown);
        assert_eq!(near(0.3, 0.02), Near::Unknown);
    }

    /// **The pieces must reach both ends of the carrier.** `z = x − 0.2 −
    /// 0.6y` meets `z = 0` in the line from `(0.2, 0)` to `(0.8, 1)`;
    /// the pcurve `u = 0.2` follows it from `v = 0` and runs on to
    /// `v = 1` after the line has left its window through the side
    /// `u = 0.45`. The window holds one arc, two boundary zeros, but the
    /// slice through the overrun end holds none and no solution lies
    /// within ε of it. Declared both ways, the overrun end is the last,
    /// then the first: red under either end's check removed.
    #[test]
    fn a_piece_short_of_either_end_of_the_carrier_refuses() {
        let wall = biq([-0.2, 0.3, 0.8], [0.0, -0.3, -0.6]);
        let boxes = NurbsBoxes::new(&wall);
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        let unread = |pc: &NurbsCurve2<f64>, ws: &[(super::ChartWindow, (f64, f64))]| {
            super::refuses_an_end(
                &boxes,
                &ground(),
                (whole, band()),
                pc,
                [&ws[0], &ws[ws.len() - 1]],
                ends_on(&wall, pc),
            )
        };
        for pts in [[(0.2, 0.0), (0.2, 1.0)], [(0.2, 1.0), (0.2, 0.0)]] {
            let pc = polyline(&pts);
            let ws = spans(&pc, &pts, 0.25);
            let r = super::meet(ws[0].0.rect, whole).unwrap();
            assert_eq!(
                boundary_zeros(&boxes, &ground(), r),
                Some(2),
                "FIXTURE: the window holds one arc"
            );
            assert_eq!(
                one_arc(
                    &boxes,
                    &ground(),
                    (whole, band()),
                    &pc,
                    &ws,
                    ends_on(&wall, &pc)
                ),
                Err(Shortfall::Short),
                "the pcurve {pts:?}"
            );
            assert!(unread(&pc, &ws), "its end alone refuses {pts:?}");
        }
        // The control: a carrier that stops on the locus.
        let pts = [(0.2, 0.0), (0.45, 5.0 / 12.0)];
        let pc = polyline(&pts);
        let ws = spans(&pc, &pts, 0.25);
        assert_eq!(
            one_arc(
                &boxes,
                &ground(),
                (whole, band()),
                &pc,
                &ws,
                ends_on(&wall, &pc)
            ),
            Ok(())
        );
        assert!(!unread(&pc, &ws), "its ends refuse nothing");
    }

    /// **In ℝ³ too, the piece must reach both ends of the carrier.** The
    /// planes `y = ½x` and `z = 0` meet in a line that enters the box
    /// `[0.1, 1] × [0, 0.3] × [−0.1, 0.1]` through its face `x = 0.1` and
    /// leaves through `y = 0.3` at `x = 0.6`. A carrier from the entry
    /// to `x = 0.9`, its end's slice `x = 0.9` holding no solution in the
    /// box, refuses, either way round: red under either end's check
    /// removed.
    #[test]
    fn an_r3_piece_short_of_either_end_of_the_carrier_refuses() {
        let n = Vec3::new(-0.5, 1.0, 0.0);
        let p1 = plane(Point3::new(0.0, 0.0, 0.0), n / n.norm());
        let p2 = plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let b = bx((0.1, 1.0), (0.0, 0.3), (-0.1, 0.1));
        assert_eq!(
            face_roots(&p1, &p2, b).map(|v| v.len()),
            Some(2),
            "FIXTURE: the box holds one piece"
        );
        let at = |x: f64, y: f64| ChainEnd::At(bx((x, x), (y, y), (0.0, 0.0)), 0);
        let (entry, overrun) = (at(0.1, 0.05), at(0.9, 0.05));
        for ends in [[entry, overrun], [overrun, entry]] {
            assert_eq!(
                one_arc_r3(&p1, &p2, (&[b], None), ends, 1e-9),
                Err(Shortfall::Short)
            );
        }
        assert_eq!(
            one_arc_r3(&p1, &p2, (&[b], None), [entry, at(0.5, 0.25)], 1e-9),
            Ok(()),
            "the control: a carrier stopping on the locus"
        );
    }

    /// **A box beside a node's cube links to it only through a boundary
    /// solution the cube holds** ([`ChainEnd::Node`]). The planes `y = ½x`
    /// and `z = 0` meet in a line through the origin; the box
    /// `[0.05, 1] × [0, 0.3] × [−0.1, 0.1]` holds one piece of it, entering
    /// at `x = 0.05`. The cube `[−0.1, 0.1]³` about the origin holds that
    /// entry, so a chain from the cube, its other end on the locus, is
    /// one arc, either way round; a box clear of the line's entry holds
    /// none, and the chain refuses unlinked; and a chain of the cube
    /// alone, a node at each end or one, reads no arc. Red under the link
    /// to a node's cube taken without a solution it holds, and under a
    /// lone cube read as an arc.
    #[test]
    fn a_box_beside_a_nodes_cube_links_only_through_a_solution_it_holds() {
        let n = Vec3::new(-0.5, 1.0, 0.0);
        let p1 = plane(Point3::new(0.0, 0.0, 0.0), n / n.norm());
        let p2 = plane(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let b = bx((0.05, 1.0), (0.0, 0.3), (-0.1, 0.1));
        let cube = bx((-0.1, 0.1), (-0.1, 0.1), (-0.1, 0.1));
        let away = bx((-0.1, 0.1), (0.1, 0.3), (-0.1, 0.1));
        let end = ChainEnd::At(bx((0.5, 0.5), (0.25, 0.25), (0.0, 0.0)), 0);
        assert_eq!(
            one_arc_r3(&p1, &p2, (&[cube, b], None), [ChainEnd::Node, end], 1e-9),
            Ok(())
        );
        assert_eq!(
            one_arc_r3(&p1, &p2, (&[b, cube], None), [end, ChainEnd::Node], 1e-9),
            Ok(())
        );
        assert_eq!(
            one_arc_r3(&p1, &p2, (&[away, b], None), [ChainEnd::Node, end], 1e-9),
            Err(Shortfall::Unlinked)
        );
        for ends in [[ChainEnd::Node, ChainEnd::Node], [ChainEnd::Node, end]] {
            assert_eq!(
                one_arc_r3(&p1, &p2, (&[cube], None), ends, 1e-9),
                Err(Shortfall::Undecided)
            );
        }
    }

    /// **A side within the band is the piece of a carrier along it, and of
    /// no other.** `z = 10⁻³x + h(y)` with `h` zero at both ends of the side
    /// `u = 0` and up to `3·10⁻⁴` below between: `|φ| ≤ ε` along the side
    /// (ε = 10⁻³), and the locus is two arcs, each `|h|/10⁻³` deep into the
    /// wall and back. A carrier on the side is the side, joined to both
    /// through wall within ε, in a window narrower than the arcs are deep as
    /// in a wider one. One at `x = 0.1` joins them across a gap and is tied
    /// to neither. Red under limb 3 taking a side within the band for a
    /// carrier that does not run along it, and under a window that refuses
    /// for its own depth.
    #[test]
    fn a_side_within_the_band_is_the_piece_of_a_carrier_along_it_alone() {
        let b = 1e-4;
        let wall = knotted(1e-3, [0.0, -2.0 * b, -b, -3.0 * b, 0.0]);
        let boxes = NurbsBoxes::new(&wall);
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        let side = super::SIDES[0];
        let readers = super::side_readers(&boxes, &ground());
        let reader = readers[0].as_ref().unwrap();
        assert!(
            matches!(
                super::read_stretch_by(reader, (side, whole), coarse().zero()),
                super::Reading::Within(_)
            ),
            "FIXTURE: the side lies within the band of the plane"
        );
        let wide = rect((0.0, 0.5), whole.v);
        let narrow = rect((0.0, 0.05), whole.v);
        for (at, r, want) in [
            (0.0, wide, Some(side)),
            (0.5e-3, wide, Some(side)),
            (2e-3, wide, None),
            (0.1, wide, None),
            (0.0, narrow, Some(side)),
        ] {
            let held = (r, on_line(at, r));
            assert_eq!(
                super::side_piece(&boxes, &ground(), (whole, &readers), held, coarse()),
                want,
                "a carrier at x = {at}, the window {r:?}"
            );
        }
        // A carrier that leaves the side between its ends does not run
        // along it: the image's hull says so, whatever its ends read.
        let bowed = (wide, rect((0.0, 0.1), whole.v));
        assert_eq!(
            super::side_piece(&boxes, &ground(), (whole, &readers), bowed, coarse()),
            None
        );
        let pts = [(0.1, 0.0), (0.1, 1.0)];
        let pc = polyline(&pts);
        let ws = spans(&pc, &pts, 0.2);
        assert!(
            one_arc(
                &boxes,
                &ground(),
                (whole, coarse()),
                &pc,
                &ws,
                ends_on(&wall, &pc)
            )
            .is_err(),
            "the window holding two arcs certified"
        );
    }

    /// **A strip whose slope turns before its zeros are held is no side's.**
    /// `z = 10⁻²·x(1 − 10x) + c`, `c = ±½·10⁻³` within ε = 10⁻³: the wall
    /// climbs from the side `u = 0` to a ridge at `x = 0.05` and falls past
    /// it, crossing the plane again, for `c > 0`, at `x = 0.14`. A window
    /// short of the ridge bounds its zeros deeper than the ridge, and past
    /// it `φ` is not monotone, so nothing joins what lies there to the side.
    /// With the wall climbing all the way the same window is the side's.
    /// A window that holds the ridge itself is no side's either. Red under the
    /// deeper strip taken unread, and under a slope not asked its sign.
    #[test]
    fn a_strip_whose_slope_turns_before_its_zeros_end_holds_no_piece() {
        let side = super::SIDES[0];
        let whole = rect((0.0, 1.0), (0.0, 1.0));
        let r = rect((0.0, 0.02), whole.v);
        for c in [0.5e-3, -0.5e-3] {
            for (bend, want) in [(10.0, None), (0.0, Some(side))] {
                let k = 1e-2;
                let control = [(0.0, c), (0.5, c + 0.5 * k), (1.0, c + k * (1.0 - bend))]
                    .into_iter()
                    .flat_map(|(x, z)| [Point3::new(x, 0.0, z), Point3::new(x, 1.0, z)])
                    .collect();
                let wall = NurbsSurface::new(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                    KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                    control,
                    vec![1.0; 6],
                )
                .unwrap();
                let boxes = NurbsBoxes::new(&wall);
                let readers = super::side_readers(&boxes, &ground());
                let held = (r, on_line(0.0, r));
                assert_eq!(
                    super::side_piece(&boxes, &ground(), (whole, &readers), held, coarse()),
                    want,
                    "c {c}, bend {bend}"
                );
                for far in [0.1, 0.2, 1.0] {
                    let r = rect((0.0, far), whole.v);
                    let held = (r, on_line(0.0, r));
                    assert_eq!(
                        super::side_piece(&boxes, &ground(), (whole, &readers), held, coarse()),
                        want,
                        "c {c}, bend {bend}, a window to x = {far}"
                    );
                }
            }
        }
    }
}
