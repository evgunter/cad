//! **Predicate 2's reach** — every band against every face of its piece
//! of the body that is not a support of its chain, in any shell, and a band
//! that adds material against the body's other pieces.
//!
//! A convex band removes the material between its supports and its
//! blend surface, a concave one adds it: call that region the band's
//! REACH. Each face the chain does not blend is read three ways, before
//! any mutation: clear of it; crossing a region that is exactly a
//! band's material, a point of the face's own boundary inside it and
//! another outside ([`BlendError::FaceClearance`], `bounded: false`),
//! which would need the band trimmed by the face; or wholly inside such
//! a region, every cell of the face's box that may hold a point of its
//! surface inside it, or inside the prism a straight band removes or
//! fills, read through the cycles read inside its caps' slivers or its
//! supports' strips and the edges its
//! exact core holds ([`prism_inside`]); inside a straight band's material
//! the face goes with it ([`Consumed`]; elsewhere that carve is not
//! built, and the request refuses [`BlendError::WhollyInside`]). A
//! face certified none of the three refuses [`BlendError::FaceClearance`]
//! with `bounded: true`. The readings make one verdict for the request
//! with a cut-off's end-face meter's ([`Unclear`]): a crossing anywhere
//! wins, then a bound, so the request reads wholly inside only when
//! every face and end-face cycle not clear does.
//!
//! That is the rule inside one piece: a solid, or the solids that a band of
//! the request fuses ([`Pieces`]). **A band reads the other pieces of
//! the body apart** ([`Neighbour`]): a blend of an assembly acts on each
//! piece by itself, and what a band does to another refuses nothing. A convex
//! band takes material off its own piece alone, so it reads no other. A
//! concave one says of each whether the material it adds overlaps it, or
//! that this did not read. The other piece is read as the request leaves it
//! ([`AmongPieces::leaves`]).
//!
//! The meter is in two halves. The reaches are built at the request's
//! scalar ([`band_reach`]); every face is then read against them, and the
//! verdict formed, on its value channel ([`read_cells`]), since what comes
//! back is a selection.
//!
//! # The region
//!
//! Each reach is an intersection of closed sets `{g ≤ 0}`, every `g`
//! 1-Lipschitz in space. A link's cross-section, in its normal sheet,
//! is bounded by each support on the ball's side, the two rays from the
//! ball's centre through the feet, the outside of the ball and the disk
//! through the edge point (a chamfer's: the supports and the strip's
//! plane). Over plane supports these bounds ARE the cross-section; over
//! a curved support they enclose it. A chamfer between coaxial supports
//! adds, ahead of the edge alone, the chord from the edge to its foot on
//! each circle the band lies outside of, which cuts off what lies past
//! the foot.
//!
//! - A straight link runs over the edge's window, closed at each end by
//!   the plane of the face it runs into, and the window widens by the
//!   cross-section's run along it, from the edge to its farther foot; at
//!   a corner patch it ends where its band meets the patch
//!   ([`PatchEnd`]). A cut-off or a cap ends the band
//!   within that plane. At a mitre of a corner that points out the band
//!   ends in the mitre's plane, and square to its edge at the edge's end but
//!   for what a third edge that leans brings past both. Where the corner
//!   points in both bands end square to their edges, and what they take past
//!   both ends is one region of its own ([`turn_reach`]). At an overrun the far band runs on past the mitre's end
//!   and is cut off by that same plane down to the third edge, so its
//!   material still ends there and the cap holds. At a mixed turn the
//!   near band ends in the far strip's plane instead ([`MixedCut`]).
//! - A circular link is taken over the whole turn, or, where its arc
//!   runs between two ends, over the arc's own window ([`ArcWindow`]),
//!   closed at a cut-off by the end face's plane, and where it meets other
//!   bands by the arc's own end. Every other bound is a function of its
//!   meridian sheet; a support off the band's axis is read about it with its
//!   departure as slack.
//! - A fillet corner patch at a trivalent vertex `v` of three requested
//!   links over planes, its ball centred at `C`: the three supports,
//!   outside the ball, inside the ball about `C` through `v`, the
//!   half-space through `C` facing `v`, and each band-end plane through
//!   `C` where `C` lies ahead of `v` along that edge. A chamfer's: the
//!   three supports and the patch plane.
//! - A fillet corner patch where a rim is round ([`RoundCorner`]): the same
//!   bounds, over a flat face and two walls square to it. A plane through
//!   `C` is stated only where the vertex and the ball's feet stand on one
//!   side of it, since a wall may curve its foot out of it.
//! - A mixed corner's patch: the torus's section between `E` and the
//!   odd band over the wedge between the pair's rests, or the mitred
//!   strip's prism between its mitres ([`mixed_corner_reach`]).
//!
//! # Why no bound cuts the band
//!
//! A bound that left out a point of the band would hide what stands
//! there, and the carve would build through it. Each holds at every size
//! the room admits. The cross-section `K` is what the two supports' traces
//! from the edge `P` to the feet, and the blend's own trace between the
//! feet, enclose; each support's stretch turns less than a half turn, and
//! in polar form about `P` the wedge between the traces is `θ ∈ [0, π)`. A
//! set with no hole in it holds `K` where it holds `K`'s boundary. The
//! outside of a disk has one, and holds `K` too: `K`'s boundary does not
//! enter the disk, so the disk is all in `K` or all out of it, and beside
//! the stretch of its circle that bounds `K` it is out.
//!
//! *A fillet* (ball centre `C`), at a rim or along a ruling:
//! - **A support's side.** The ball lies on that side of the whole line or
//!   circle, so the other support's foot does. The other stretch starts at
//!   `P` into that side, and a circle or line meets the trace once more at
//!   most: it would end on the far side if it had crossed.
//! - **The sector.** Between the contacts, facing `P`, the ball turns less
//!   than a half turn: a half turn is where the two offset traces touch,
//!   and the room ends there. Each stretch, less than a half turn of a
//!   circle whose centre is on its own ray's line, stays on its side of
//!   both rays.
//! - **Outside the ball.** The supports touch the ball and do not enter it,
//!   and the disk is out of `K` beside the band's own arc.
//! - **The disk through `P`.** On each stretch the distance from `C` grows
//!   all the way from the foot to `P`.
//!
//! *A chamfer* of setback `d`, on two coaxial traces. The chords from `P`
//! to the feet are both `d` long and stand `Δ ∈ (0, π)` apart
//! ([`super::arms::setback_room`]); `K` is their triangle, with a cap added
//! where the band is inside a circle and one taken off where it is outside.
//! - **The generator.** The triangle's angle at a foot is below a right
//!   angle, and so is the angle a cap adds there.
//! - **A line's side.** A cap turns no farther from the line than the other
//!   trace's tangent, `θ < π`.
//! - **Outside a circle.** The room has the generator leave its foot off
//!   the circle, and a line that leaves a disk does not return; the other
//!   stretch then ends outside, so it has not crossed. The disk is out of
//!   `K` beside the support's own stretch.
//! - **Inside a circle**, where the other foot is in it: the triangle is,
//!   and the other stretch ends inside, so it has not crossed.
//! - **Inside a circle or behind the line across it at `P`**, where the
//!   other foot is not. Ahead of that line and beyond its own foot's
//!   direction, `K` reaches at most `d` from `P`, and the circle more.
//! - **The chord on a circle the band is outside of, or behind `P`.** The
//!   triangle is on its side. The other support's cap passes the chord's
//!   line only at more than a half turn from the chord and, `Δ` and the
//!   cap's own angle being below `π` and `π/2`, at less than three quarters
//!   of one: behind `P`.
//!
//! *A chamfer between two planes* takes the triangle `P`, `Fa`, `Fb`, which
//! the supports and the strip's plane through both feet bound exactly.
//!
//! *Everywhere:*
//! - **A cone's side** is its own nappe's line, on which `P` and the foot
//!   lie. Its distance is zero on both nappes, and past the apex the band
//!   may reach into the other, which is no part of the support.
//! - **A plane support's side** holds a straight link's cross-section, a
//!   wedge's corner between two planes.
//! - **An end plane** (a cap, a mitre, a section, a mixed cut) is where the
//!   band stops, and the band is on the side of it that the edge runs to
//!   from there. A mixed cut need not cross the edge between its ends.
//! - **The window along a straight spine**, at an end plane, is widened by
//!   the farther foot's distance from `P` times the plane's lean, and no
//!   point of `K` is farther from `P` than that foot: along each stretch
//!   the distance grows from `P` to its foot, along a ball's arc it grows
//!   away from the side facing `P` to a foot, and along a strip it is
//!   greatest at an end.
//! - **The window's end at a uniform corner patch.** Rolled into the
//!   corner, the ball's centre keeps to the corner's cone from `C`. A
//!   point it takes is nearest that cone on the line of one edge's
//!   centres, past `C`'s station, which is that edge's band, or at `C`,
//!   which is the patch. A chamfer's window runs back to the vertex and
//!   to every foot; what its strip takes behind the vertex the patch's
//!   plane or another strip takes too.
//! - **An arc's wedge** holds a piece under a half turn, its middle inside.
//! - **The box** holds everything within `K`'s reach of its spine point:
//!   a fillet's disk, and a chamfer's `d`.
//! - **A fillet patch's bounds.** A point `x` of it is ahead of the vertex
//!   `v` along the corner's edges and behind `C` along each, so
//!   `(x − C)·(x − v) ≤ 0`: it is in the ball on `vC`, which lies in the
//!   ball about `C` through `v` and on `v`'s side of `C`.
//! - **A mixed corner's bounds** hold its patch's extreme points, where
//!   each is built ([`mixed_corner_reach`]).
//!
//! `tests/a_reach_holds_every_point_its_blend_changes.rs` holds these to
//! what blends of random shapes change.
//!
//! # The meter
//!
//! A link's reach skips its chain's supports, the faces its own window
//! ends in, and any face on a support's stored surface whose side bounds
//! it (that face lies on the side's zero set). A face the window ends in
//! is one the band runs into, judged by predicate 6 and the surgery:
//! a plane the reach is capped by, so it lies on the reach's boundary
//! (a curved one is the battery's refusal, and the reach fails loud on
//! it), or a support of a corner patch's links. What the band takes of
//! such a face is the cut-off's sliver, which the surgery's ring pass
//! meters too (arm (c)); a feature standing in it is refused here
//! first-hand, since its own faces lie in the band's material. At an
//! overrun arm (c) reads the far band's whole sliver on the near band's
//! support, a bound larger than the overrun, so a chamfer's also
//! refuses some features the overrun clears
//! (`work/band/a-turns-overrun-meters-the-whole-cut-off-sliver.md`).
//! A face at another link's end bounds nothing here and is metered like
//! any other. A support of
//! another chain of the request is metered by what survives that
//! chain's band: a cell inside the strip the band replaces is clear.
//! The other band's surface is metered too, except a concave band's
//! inside a convex band's reach, and except between chains that meet at
//! a vertex.
//!
//! Faces are pruned by their certified boxes ([`topo::FaceBoxes`]).
//! Each survivor is cut into cells, in the reach's meridian sheet or in
//! space ([`metered`]); a cell is clear when a lower bound over it of
//! the face's own surface distance or of one of the reach's bounds is
//! positive. A cell neither clears is halved until it clears, its half
//! diagonal falls within the band's `escalate`, or the face's
//! [`CELL_BUDGET`] is spent. A walk that certifies nothing says which
//! ([`Stop`]), and the refusal says it too: [`BlendError::FaceClearance`]
//! at a floor it found, [`BlendError::ReachSpent`] where the work ran out
//! and it found none. The face's margin is the least cell bound:
//! a cell of the surface may lie outside the face's trim, so a clear
//! face can be refused uncertified, never the reverse. The inside
//! reading is the same walk from the other side ([`inside_bound`]), over
//! the face's whole box: a face whose surface leaves the material
//! outside its trim is read uncertified, never inside.

#![cfg_attr(
    not(any(test, feature = "test-support")),
    allow(
        unreachable_pub,
        reason = "each `pub` is for the test support's re-export, which the feature opens"
    )
)]

mod beside;
mod grown;

pub use grown::GrownBand;
pub(crate) use grown::grown_neighbours;
#[cfg(any(test, feature = "test-support"))]
pub use grown::grown_reach;
#[cfg(any(test, feature = "test-support"))]
pub use grown::region_reach;

use geom_core::UnitVec3;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::scalar_map::MapScalar;
use geom_core::work::{Allowed, Cap, Counted, Counter, RanOut};
use std::collections::{BTreeMap, VecDeque};

use geom::cover::{BoxAxes, Cover};
use geom::{Curve3, Frame, Nearest, Surface};
use geom_brep::Convexity;
use geom_core::k_stats::{CandidateRead, SearchSite, TestSite, mark_search, try_candidate};
use geom_core::{Band, Bounds, Decide, Margin, Point3, Real, RigidMotion, Sign, Size, Tol, Vec3};
use topo::{Body, EdgeKey, EntityId, FaceBoxes, FaceKey, LoopKey, SolidKey, SurfaceKey, VertexKey};

use super::arms::{EdgeBlend, chamfer_corner_patch, corner_ball, line_meet};
use super::band_end::{MixedVertex, RoundCorner, Turn, TurnRunOut};
use super::battery::{
    SupportPairs, ball_side, carrier_of, classified, face_clearance_margin, junction_pairs,
    measured, outward, sided,
};
use super::build::corner_missed;
use super::chain::{Chain, ChainClosure, ContactLink, Link, LinkSite, Meet};
use super::open::planar::{MixedGeometry, MixedLink, mixed_corner_geometry};
use super::seam::SeamRim;
use super::surgery::{disagrees, loop_walk, surface_missed, unresolved, unwalked};
use super::{BlendDecision, BlendError, BlendKind, BlendSite, carrier_frame_refused, classify};

/// How many cells one face may be cut into against one reach before it
/// is refused uncertified: the meter's cost ceiling per pair, which
/// keeps the predicate near-linear in the body. A spent budget folds the
/// reach's bound alone over cells that did not clear, which is below
/// `escalate`, so no value of it can pass a face, only decide how far a
/// clear one is chased before it is refused ([`BlendError::ReachSpent`]).
// work-bound: cap — refuses as `BlendError::ReachSpent`, where no other reading clears the face; the size that builds in its place, which the refusal states, turns on it too
const CELL_BUDGET: Cap = Cap::new(
    &Counted {
        name: "blend_reach_cells",
        unit: "cells of a face beside a band",
    },
    4096,
);

/// **How a reading that certified nothing ended.** The floor is where
/// what stands at it refuses whatever the rest would say, and the cap is
/// everything else that ran out: the test is what more work could change.
///
/// A piece is at its floor when it is no longer than `escalate`, the
/// shortest length the band tells from nothing, or when the `f64` grid
/// cannot halve it. Every piece of a walk has to certify, so one such
/// piece left uncertified settles its walk. A walk that runs out of work
/// holding none looks for one below the pieces it has left
/// ([`leads_to_floor`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// Nothing was searched: the reading does not take what it was asked
    /// of (a face of another shape, a band with no exact core).
    Unread,
    /// More work would certify nothing.
    Floor,
    /// The allowed work ran out, and nothing read showed a floor.
    Spent(RanOut),
}

impl Stop {
    /// Where a walk out of `work` stands: at its floor where `floor`.
    fn out_of(work: &Counter, floor: bool) -> Self {
        if floor {
            Self::Floor
        } else {
            Self::Spent(work.ran_out())
        }
    }

    /// The cap, where that is what stopped it.
    fn ran_out(self) -> Option<RanOut> {
        match self {
            Self::Unread | Self::Floor => None,
            Self::Spent(out) => Some(out),
        }
    }
}

/// **The cap that left a reading open, asked for**: `None` where more
/// work would change nothing. Asking may cost a look for a floor
/// ([`leads_to_floor`]), so only a refusal that says the answer asks.
type Open<'a> = Box<dyn FnOnce() -> Option<RanOut> + 'a>;

/// How many pieces [`leads_to_floor`] opens. It decides only which of two
/// words a refused walk ends on: a floor not found in so many is told as
/// the cap that ran out, which it did.
// work-bound: cap — the refusal it is asked for stands, told as the cap's
const FLOOR_READS: usize = 1024;

/// **What a walk reads a piece as.** A walk and its look for a floor read
/// by one and the same closure, so what the look calls a floor is what the
/// walk would have called one.
struct Reading<T, P> {
    /// The bound of what the walk reads against, over the piece.
    inner: T,
    /// How far the piece certainly stands off the walked surface, where
    /// that is read.
    off: Option<T>,
    /// What certifies the piece, where it is surely positive.
    clear: T,
    /// Compared with `escalate`: at or below it the piece is at its floor.
    width: f64,
    halves: [P; 2],
    /// Whether both halves are smaller: not where the `f64` grid gives
    /// the piece back.
    narrower: bool,
}

/// **Whether a floor is found below a piece `left` by a walk that ran out
/// of work**: depth first, the piece whose `middle` clears least before
/// its neighbours, by the walk's own `read`, unmarked, since the walk is
/// refused either way. It reads the middle of each piece left once, then
/// opens at most [`FLOOR_READS`] pieces, each one reading, and two more
/// for the middles of its halves.
///
/// The walks go breadth first, so a cap meets them with every piece
/// large, and without this look a wall that plainly crosses the band
/// would be told that work ran out. A floor it finds is one: the walk
/// with more work would end on that piece. One it does not find may be
/// there all the same, which is a miss and no rule: a wall shallow in the
/// band's material, or just touching it, is found out at some depths and
/// not at others
/// (`work/scalar/a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths.md`).
// sole-bounds: selection — the order in which a refused walk's pieces are read for a floor, and which
// of two words it ends on; nothing is certified by it and no bound moves
fn leads_to_floor<T: Bounds, P>(
    left: Vec<P>,
    middle: &dyn Fn(&P) -> P,
    read: &dyn Fn(&P) -> Reading<T, P>,
    band: Band,
) -> bool {
    // A poisoned reading is the lowest.
    let keyed = |piece: P| match certified_lo(read(&middle(&piece)).clear) {
        x if x.is_nan() => (f64::NEG_INFINITY, piece),
        x => (x, piece),
    };
    let mut left: Vec<(f64, P)> = left.into_iter().map(keyed).collect();
    // The lowest last, to be opened first.
    left.sort_by(|p, q| q.0.total_cmp(&p.0));
    let search = geom_core::work::Search::open();
    for _ in 0..FLOOR_READS {
        search.round();
        let Some((_, piece)) = left.pop() else {
            return false;
        };
        let reading = read(&piece);
        if certain(reading.clear, band) {
            continue;
        }
        let poisoned = certified_lo(reading.clear).is_nan();
        if at_floor(reading.width, band) || !reading.narrower || poisoned {
            return true;
        }
        let [p, q] = reading.halves.map(keyed);
        left.extend(if p.0 < q.0 { [q, p] } else { [p, q] });
    }
    false
}

/// How many places along an edge, ends included, a three-way reading
/// reads for a witness: a point of a face's boundary inside the band's
/// material or out of it, or of an end-face edge inside the sliver or
/// out of it. Each witness is decided where it is read, so the count
/// decides only how readily a crossing is told from a bound.
// work-bound: unspendable — every place is read, and whether a witness is met turns on how many
pub(in crate::blend) const EDGE_SAMPLES: u32 = 9;

/// **Whether a reading is certainly positive, by `escalate`**: the one
/// home of that threshold in the blend. Two kinds of reader take it:
///
/// - the reach's metering, where a cell surely clear is not subdivided
///   and a face surely clear is not read again in the sheet
///   ([`metered`]), so its clearance readings are never taken;
/// - the three-way witness readings (the reach's and the surgery's
///   value classifiers), where it makes a point a witness: certainly
///   inside or outside, so which arm the reading takes and which
///   decisions follow.
///
/// A reading that is never reported is not classified, so the threshold
/// is no logged decision. Every outcome steers what is decided next, so
/// each is marked under its caller's `site`
/// ([`geom_core::k_stats::mark_outcome`]): two runs whose
/// readings answered differently part there, and the first-turn reading
/// names no flip read off other cells or other witnesses. Marking every
/// call, the classifiers included, is the safe side of the trade: an
/// unmarked outcome that steers is an unlogged branch the first turn
/// cannot see, and a marked one that turned out not to steer costs only
/// a step on the path.
// sole-bounds: selection — whether a three-way witness is certain, by `escalate`. It selects only
// between a reading that counts as inside, crossing or a refusal of the request and one that falls
// back to a bound. A point it does not certify leaves the request refused as a bound, never built
// and never read inside, and the margins it does report are classified at the funnel
pub(in crate::blend) fn sure<T: Bounds>(site: TestSite, x: T, band: Band) -> bool {
    geom_core::k_stats::mark_outcome(site, certain(x, band))
}

/// [`sure`]'s reading, unmarked, for [`leads_to_floor`] alone: nothing
/// that is decided next follows from it.
// sole-bounds: selection — `sure`'s own threshold, read where a refused walk says which of its two
// stops it met; it certifies nothing and moves no bound
fn certain<T: Bounds>(x: T, band: Band) -> bool {
    certified_lo(x) >= band.escalate()
}

/// **Whether a reading is certainly below `-escalate`**: [`sure`]'s other
/// side, strict, for a depth certainly inside by the band (a face's
/// boundary vertex inside a band's material, whose clearance is then
/// read). Marked as [`sure`] is.
// sole-bounds: selection — `sure`'s other side, whether a depth is certainly below `-escalate`. Its
// one reader, `screened`, takes it to choose which support vertices' depths it hands to
// `face_clearance_margin`, and that door, not this read, decides whether the request refuses,
// classifying the margin at the funnel. A vertex it does not certify is not read as a feature, the
// branch the f64 lane takes at the same value channel
fn sure_below<T: Bounds>(site: TestSite, x: T, band: Band) -> bool {
    geom_core::k_stats::mark_outcome(site, certified_hi(x) < -band.escalate())
}

/// **Whether a cell, a sheet rectangle or an edge piece is too fine to
/// halve usefully**, by `escalate`: its size `width` (an upper bound)
/// at most the band's threshold. It stops a subdivision, so which
/// readings follow, and is marked as [`sure`] is.
fn fine(site: TestSite, width: f64, band: Band) -> bool {
    geom_core::k_stats::mark_outcome(site, at_floor(width, band))
}

/// [`fine`]'s reading, unmarked: for a walk that ends on it or on its cap
/// either way, where it says only which.
fn at_floor(width: f64, band: Band) -> bool {
    width <= band.escalate()
}

/// Where [`sure`], [`sure_below`] and [`fine`] are asked in the reach,
/// one site per call, so a parting names which reading parted.
const VERTEX_INSIDE: TestSite = TestSite::new(
    "blend_reach_vertex_inside",
    "a face's boundary vertex lies surely inside a band's material",
);
const CELL_CLEAR: TestSite = TestSite::new(
    "blend_reach_cell_clear",
    "a metered cell reads surely clear",
);
const FACE_CELL_FINE: TestSite = TestSite::new(
    "blend_reach_face_cell_fine",
    "a cell of the face bound is too fine to halve",
);
const CELL_OFF_SURFACE: TestSite = TestSite::new(
    "blend_reach_cell_off_surface",
    "a cell of the inside bound lies surely off the surface",
);
const CELL_INSIDE: TestSite = TestSite::new(
    "blend_reach_cell_inside",
    "a cell of the inside bound lies surely inside the core",
);
const INSIDE_CELL_FINE: TestSite = TestSite::new(
    "blend_reach_inside_cell_fine",
    "a cell of the inside bound is too fine to halve",
);
const RECT_MISSES_R: TestSite = TestSite::new(
    "blend_reach_rect_misses_r",
    "a sheet rectangle is surely empty across its radius",
);
const RECT_MISSES_Z: TestSite = TestSite::new(
    "blend_reach_rect_misses_z",
    "a sheet rectangle is surely empty along its height",
);
const RECT_FINE: TestSite = TestSite::new(
    "blend_reach_rect_fine",
    "a sheet rectangle is too fine to halve",
);
const EDGE_INSIDE: TestSite = TestSite::new(
    "blend_reach_edge_inside",
    "an edge piece lies surely inside the core",
);
const EDGE_FINE: TestSite = TestSite::new(
    "blend_reach_edge_fine",
    "an edge piece is too fine to halve",
);
const EDGE_SETTLED_FINE: TestSite = TestSite::new(
    "blend_reach_edge_settled_fine",
    "an edge piece is too fine to refine further",
);
const BOUNDARY_OUT: TestSite = TestSite::new(
    "blend_reach_boundary_out",
    "a face's boundary reaches surely out of the band",
);
const PLANE_OFF_TANGENT: TestSite = TestSite::new(
    "blend_reach_plane_off_tangent",
    "a plane face surely turns off the band's tangent",
);
const STRIP_CORNER: TestSite = TestSite::new(
    "blend_reach_strip_corner",
    "a strip's corner lies surely inside along the strip",
);
const DEEPEST: TestSite = TestSite::new(
    "blend_reach_deepest",
    "a face's reading in the band is surely positive",
);
const METERED: TestSite = TestSite::new(
    "blend_reach_metered",
    "a metered face bound reads surely clear",
);
/// The reach's face-box query ([`topo::FaceBoxes::meeting`]).
const STRIP_FACES: SearchSite = SearchSite::new(
    "blend_reach_strip_faces",
    "the faces whose boxes meet a strip's reach",
);
/// The query for the faces a solid holding a point has on a ray from it
/// ([`read_cells`]).
const HOLDING_FACES: SearchSite = SearchSite::new(
    "blend_reach_holding_faces",
    "the faces whose boxes meet a ray from a crease a band fills",
);
/// The reach's search of the request's other bands, clear as a face is.
const STRIP_BANDS: SearchSite = SearchSite::new(
    "blend_reach_strip_bands",
    "the other bands whose reaches meet a strip's",
);
/// The edge refinement's settled-piece test.
const SETTLED: TestSite = TestSite::new(
    "blend_reach_edge_settled",
    "an edge piece reads well clear of its size",
);

/// A rectangle of a meridian sheet: `[ρ_lo, ρ_hi, z_lo, z_hi]`.
type Rect<T> = [T; 4];

/// A 1-Lipschitz function of the meridian-sheet coordinates `(ρ, z)`.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
enum SheetFn<T: Real> {
    /// `α·ρ + β·z + γ`, with `α² + β² = 1`.
    Line { alpha: T, beta: T, gamma: T },
    /// `σ·(|(ρ, z) − (p, q)| − r)`, `|σ| = 1`.
    Circle { p: T, q: T, r: T, sigma: T },
    /// `σ·(ρ·cos − |z − q|·sin)`, `|σ| = 1`: a cone about the axis with
    /// its apex at `z = q`, on both nappes.
    Cone { q: T, cos: T, sin: T, sigma: T },
    /// `σ·min(f(ρ, z), α·ρ + β·z + γ)`, with `α² + β² = 1` and
    /// `|σ| = 1`: where `f` holds, or behind a line.
    OrBehind {
        of: Ahead<T>,
        alpha: T,
        beta: T,
        gamma: T,
        sigma: T,
    },
}

/// What a [`SheetFn::OrBehind`] reads ahead of its line.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
enum Ahead<T: Real> {
    /// `|(ρ, z) − (p, q)| − r`.
    Circle { p: T, q: T, r: T },
    /// `α·ρ + β·z + γ`, with `α² + β² = 1`.
    Line { alpha: T, beta: T, gamma: T },
}

impl<T: Real> Ahead<T> {
    fn sheet(self) -> SheetFn<T> {
        match self {
            Self::Circle { p, q, r } => SheetFn::Circle {
                p,
                q,
                r,
                sigma: T::one(),
            },
            Self::Line { alpha, beta, gamma } => SheetFn::Line { alpha, beta, gamma },
        }
    }

    /// This, or behind the line through `at` square to `toward`, a
    /// vector of the sheet that points ahead.
    fn or_behind(self, at: (T, T), toward: (T, T)) -> SheetFn<T> {
        let len = (toward.0.powi(2) + toward.1.powi(2)).sqrt();
        let (alpha, beta) = (toward.0 / len, toward.1 / len);
        SheetFn::OrBehind {
            of: self,
            alpha,
            beta,
            gamma: -(alpha * at.0 + beta * at.1),
            sigma: T::one(),
        }
    }
}

impl<T: Real> SheetFn<T> {
    fn at(&self, rho: T, z: T) -> T {
        match *self {
            Self::Line { alpha, beta, gamma } => alpha * rho + beta * z + gamma,
            Self::Circle { p, q, r, sigma } => {
                sigma * (((rho - p).powi(2) + (z - q).powi(2)).sqrt() - r)
            }
            Self::Cone { q, cos, sin, sigma } => sigma * (rho * cos - (z - q).abs() * sin),
            Self::OrBehind {
                of,
                alpha,
                beta,
                gamma,
                sigma,
            } => sigma * of.sheet().at(rho, z).min(alpha * rho + beta * z + gamma),
        }
    }

    /// The function's range over a sheet rectangle, exactly: an affine
    /// function is extreme at a corner, a distance from a point is
    /// nearest where the point clamps into the rectangle and farthest at
    /// a corner, and the cone's form is monotone in `ρ` and in `|z − q|`.
    /// The lesser of two is enclosed by the lesser of their ends.
    fn range(&self, [r0, r1, z0, z1]: Rect<T>) -> (T, T) {
        let signed =
            |sigma: T, a: T, b: T| ((sigma * a).min(sigma * b), (sigma * a).max(sigma * b));
        match *self {
            Self::Line { .. } => {
                let v = [
                    self.at(r0, z0),
                    self.at(r0, z1),
                    self.at(r1, z0),
                    self.at(r1, z1),
                ];
                (
                    v[0].min(v[1]).min(v[2]).min(v[3]),
                    v[0].max(v[1]).max(v[2]).max(v[3]),
                )
            }
            Self::Circle { p, q, r, sigma } => {
                let (near, far) = rect_distance([r0, r1, z0, z1], p, q);
                signed(sigma, near - r, far - r)
            }
            Self::Cone { q, cos, sin, sigma } => {
                let (a, b) = (z0 - q, z1 - q);
                let z_near = a.max(-b).max(T::zero());
                let z_far = a.abs().max(b.abs());
                signed(sigma, r0 * cos - z_far * sin, r1 * cos - z_near * sin)
            }
            Self::OrBehind {
                of,
                alpha,
                beta,
                gamma,
                sigma,
            } => {
                let rect = [r0, r1, z0, z1];
                let (near, far) = of.sheet().range(rect);
                let (lo, hi) = Self::Line { alpha, beta, gamma }.range(rect);
                signed(sigma, near.min(lo), far.min(hi))
            }
        }
    }

    /// `w` times this function, `|w| = 1`.
    fn scaled(self, w: T) -> Self {
        match self {
            Self::Line { alpha, beta, gamma } => Self::Line {
                alpha: alpha * w,
                beta: beta * w,
                gamma: gamma * w,
            },
            Self::Circle { p, q, r, sigma } => Self::Circle {
                p,
                q,
                r,
                sigma: sigma * w,
            },
            Self::Cone { q, cos, sin, sigma } => Self::Cone {
                q,
                cos,
                sin,
                sigma: sigma * w,
            },
            Self::OrBehind {
                of,
                alpha,
                beta,
                gamma,
                sigma,
            } => Self::OrBehind {
                of,
                alpha,
                beta,
                gamma,
                sigma: sigma * w,
            },
        }
    }
}

/// How far `c` lies outside `[lo, hi]`; zero inside.
fn gap<T: Real>(lo: T, hi: T, c: T) -> T {
    (lo - c).max(c - hi).max(T::zero())
}

/// How far the direction `b` is from the unit axis `a` either way: the
/// chord `|b̂ − ±a|`.
fn tilt<T: Real>(b: Vec3<T>, a: Vec3<T>) -> T {
    let b = b.normalize();
    (b - a).norm().min((b + a).norm())
}

/// `±1` where the sign of `x` is decided past the bracket, `0` where it
/// is not. A bound
/// scaled by an undecided sign is `≡ 0`, which clears no cell, excuses
/// none and places no point inside a core: vacuous, never wrong.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: decides a
// reference point's side of a bound past its bracket (a vacuous bound where not)
fn sign<T: Decide + Bounds>(x: T) -> T {
    if certified_lo(x) > 0.0 {
        T::one()
    } else if certified_hi(x) < 0.0 {
        -T::one()
    } else {
        T::zero()
    }
}

/// The nearest and farthest distance from the sheet point `(p, q)` to a
/// sheet rectangle.
fn rect_distance<T: Real>([r0, r1, z0, z1]: Rect<T>, p: T, q: T) -> (T, T) {
    let span = |lo: T, hi: T, c: T| (c - lo).abs().max((hi - c).abs());
    (
        (gap(r0, r1, p).powi(2) + gap(z0, z1, q).powi(2)).sqrt(),
        (span(r0, r1, p).powi(2) + span(z0, z1, q).powi(2)).sqrt(),
    )
}

/// What a bound of a reach stands for: a support's side (the support's
/// own surface is its zero set), the band itself (the blend surface's
/// side: the ball, or the chamfer strip, or a corner patch), the disk
/// through the edge point, or anything else (a sector, a window, an end
/// face).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Side(FaceKey),
    Band,
    /// The disk through the edge point, about the ball's centre.
    Disk,
    Other,
}

/// A bound with its role.
type Tagged<T> = (Role, Bound<T>);

/// One 1-Lipschitz bound `g`; the reach is `{g ≤ 0}` over all of them.
#[derive(Clone, Debug, geom_core::MapScalar)]
enum Bound<T: Real> {
    /// `g = n·x − d`, `n` unit.
    Affine { n: Vec3<T>, d: T },
    /// The distance `ρ(x)` from the line `axis`, its direction unit:
    /// `g = ρ − r` when `inside`, `r − ρ` otherwise.
    Tube {
        axis: geom::Line<T>,
        r: T,
        inside: bool,
    },
    /// `g = r − |x − o|`: outside the ball of radius `r` about `o`.
    OutsideBall { o: Point3<T>, r: T },
    /// `g = |x − o| − r`: inside the ball of radius `r` about `o`.
    InsideBall { o: Point3<T>, r: T },
    /// `g = f(ρ, z) − slack` in the meridian sheet about `axis`, its
    /// direction unit.
    Sheet {
        axis: geom::Line<T>,
        f: SheetFn<T>,
        slack: T,
    },
    /// `w` times a surface's own signed distance ([`surface_distance`]),
    /// `|w| = 1`.
    Side { s: Surface<T>, w: T },
    /// [`Self::Side`] no farther than `r` from `o`, and nothing beyond: the
    /// lesser of the two, `min(w·d, r − |x − o|)`.
    SideNear {
        s: Surface<T>,
        w: T,
        o: Point3<T>,
        r: T,
    },
}

/// The axial coordinate and the distance from the axis of `x`, about
/// `axis`, as `(ρ, z)`.
fn sheet_of<T: Real>(axis: geom::Line<T>, x: Point3<T>) -> (T, T) {
    let (z, rho) = axis.height_and_distance(x);
    (rho, z)
}

/// The largest of a box's eight corner values of `f`.
fn corner_max<T: Real>(lo: Point3<T>, hi: Point3<T>, f: impl Fn(Point3<T>) -> T) -> T {
    let pick = |i: usize| {
        Point3::new(
            if i & 1 == 0 { lo.x } else { hi.x },
            if i & 2 == 0 { lo.y } else { hi.y },
            if i & 4 == 0 { lo.z } else { hi.z },
        )
    };
    (1..8).fold(f(pick(0)), |m, i| m.max(f(pick(i))))
}

/// The distance from `o` to the nearest point of `cell`: `o` clamped
/// into the box.
fn nearest<T: Real>(o: Point3<T>, cell: &Cell<T>) -> T {
    (gap(cell.lo.x, cell.hi.x, o.x).powi(2)
        + gap(cell.lo.y, cell.hi.y, o.y).powi(2)
        + gap(cell.lo.z, cell.hi.z, o.z).powi(2))
    .sqrt()
}

/// A cell: its two corners, its centre, its half extents, and the length
/// of its half diagonal (the Lipschitz lever of a bound over it).
struct Cell<T: Real> {
    lo: Point3<T>,
    hi: Point3<T>,
    c: Point3<T>,
    half: Vec3<T>,
    lever: T,
}

/// **The step from a box's corner to the scalar**, at a scalar that
/// carries no tangent: a place ([`Real::from_place`]; `geom-core`'s
/// README, DL5.2). Whatever is read over a box is a bound over every point
/// of it, and the boxes a verdict rests on cover the face or the edge
/// wherever they are cut, so where a corner stands moves how tight a bound
/// is and never what it bounds. The zero-size cells of [`leads_to_floor`]
/// cover nothing: they pick which of two refusals is named, and no more.
fn box_corner<T: Real>(v: [f64; 3]) -> Point3<T> {
    let [x, y, z] = v;
    Point3::new(T::from_place(x), T::from_place(y), T::from_place(z))
}

/// [`Cell::new`], handed to a walk that only reads brackets. Every caller
/// hands that one function. It is a parameter so that the walk's bound stays
/// the bracket's alone, which is what its `sole-bounds` marker argues from:
/// calling [`Cell::new`] there would bound the walk by `Real<Value = T>` too.
type CellAt<T> = fn([f64; 3], [f64; 3]) -> Cell<T>;

impl<T: Real<Value = T>> Cell<T> {
    /// The cell between the corners `lo` and `hi` ([`box_corner`]).
    fn new(lo: [f64; 3], hi: [f64; 3]) -> Self {
        let (lo, hi) = (box_corner(lo), box_corner(hi));
        let half = (hi - lo) / T::from_f64(2.0);
        Self {
            lo,
            hi,
            c: lo + half,
            half,
            lever: half.norm(),
        }
    }
}

impl<T: Real> Cell<T> {
    /// How far a unit-normal affine function varies from the centre.
    fn spread(&self, n: Vec3<T>) -> T {
        n.x.abs() * self.half.x + n.y.abs() * self.half.y + n.z.abs() * self.half.z
    }
}

/// **A cell's rectangle in the meridian sheet** about `axis`, its
/// direction unit, enclosing every point of the cell. The axial range is
/// exact (it is affine); the top of the distance from the axis is exact
/// (a convex function peaks at a corner); its bottom is the centre's,
/// less the cell's own reach across the axis.
fn sheet_box<T: Real>(axis @ geom::Line { dir: a, .. }: geom::Line<T>, cell: &Cell<T>) -> Rect<T> {
    let (rc, zc) = sheet_of(axis, cell.c);
    let dz = cell.spread(a.get());
    let across = corner_max(cell.lo, cell.hi, |x| {
        geom::Line {
            origin: cell.c,
            dir: a,
        }
        .distance(x)
    });
    let top = corner_max(cell.lo, cell.hi, |x| sheet_of(axis, x).0);
    [(rc - across).max(T::zero()), top, zc - dz, zc + dz]
}

impl<T: Real> Bound<T> {
    /// Whether the region `g ≤ 0` is convex.
    fn convex(&self) -> bool {
        matches!(
            self,
            Self::Affine { .. } | Self::Tube { inside: true, .. } | Self::InsideBall { .. }
        )
    }

    /// The lesser of what `read` gives of a [`Self::SideNear`]'s two parts,
    /// or of the one that any other bound is.
    fn apart(&self, read: impl Fn(&Self) -> T) -> T {
        match self {
            Self::SideNear { s, w, o, r } => {
                let side = Self::Side {
                    s: s.clone(),
                    w: *w,
                };
                read(&side).min(read(&Self::OutsideBall { o: *o, r: *r }))
            }
            _ => read(self),
        }
    }

    /// `g(x)`.
    fn at(&self, x: Point3<T>) -> T {
        match self {
            Self::Affine { n, d } => (x - Point3::origin()).dot(*n) - *d,
            Self::Tube { axis, r, inside } => {
                let (rho, _) = sheet_of(*axis, x);
                if *inside { rho - *r } else { *r - rho }
            }
            Self::OutsideBall { o, r } => *r - (x - *o).norm(),
            Self::InsideBall { o, r } => (x - *o).norm() - *r,
            Self::Sheet { axis, f, slack } => {
                let (rho, z) = sheet_of(*axis, x);
                f.at(rho, z) - *slack
            }
            Self::Side { s, w } => match surface_distance(s, x) {
                Some(d) => *w * d,
                None => T::zero(),
            },
            Self::SideNear { .. } => self.apart(|b| b.at(x)),
        }
    }

    /// `g(x)` where the bound is read as a statement about the band's
    /// own material: a sheet bound's slack, which ENCLOSES the band,
    /// counts the other way.
    fn at_strict(&self, x: Point3<T>) -> T {
        match self {
            Self::Sheet { slack, .. } => self.at(x) + *slack + *slack,
            _ => self.at(x),
        }
    }

    /// A lower bound of `g` over `cell`: exact for an affine bound, for
    /// the far side of a tube and for the outside of a ball; read off
    /// the cell's sheet rectangle ([`sheet_box`]) for a sheet bound and
    /// for the near side of a tube; from the surface's own range for a
    /// side.
    fn low(&self, cell: &Cell<T>) -> T {
        match self {
            Self::Affine { n, .. } => self.at(cell.c) - cell.spread(*n),
            Self::Tube { axis, r, inside } => {
                let b = sheet_box(*axis, cell);
                if *inside { b[0] - *r } else { *r - b[1] }
            }
            Self::OutsideBall { o, r } => *r - corner_max(cell.lo, cell.hi, |x| (x - *o).norm()),
            Self::InsideBall { o, r } => nearest(*o, cell) - *r,
            Self::Sheet { axis, f, slack } => f.range(sheet_box(*axis, cell)).0 - *slack,
            Self::Side { s, w } => match surface_range(s, cell) {
                Some((lo, hi)) => (*w * lo).min(*w * hi),
                None => self.at(cell.c) - cell.lever,
            },
            Self::SideNear { .. } => self.apart(|b| b.low(cell)),
        }
    }

    /// An upper bound of `g` over `cell`, by the same reads as [`Self::low`]
    /// from the other side: the whole cell lies in `{g ≤ 0}` when it is
    /// not positive.
    fn high(&self, cell: &Cell<T>) -> T {
        match self {
            Self::Affine { n, .. } => self.at(cell.c) + cell.spread(*n),
            Self::Tube { axis, r, inside } => {
                let b = sheet_box(*axis, cell);
                if *inside { b[1] - *r } else { *r - b[0] }
            }
            Self::OutsideBall { o, r } => *r - nearest(*o, cell),
            Self::InsideBall { o, r } => corner_max(cell.lo, cell.hi, |x| (x - *o).norm()) - *r,
            Self::Sheet { axis, f, slack } => f.range(sheet_box(*axis, cell)).1 - *slack,
            Self::Side { s, w } => match surface_range(s, cell) {
                Some((lo, hi)) => (*w * lo).max(*w * hi),
                None => self.at(cell.c) + cell.lever,
            },
            Self::SideNear { .. } => self.apart(|b| b.high(cell)),
        }
    }

    /// [`Self::high`] read as a statement about the band's own material,
    /// as [`Self::at_strict`] reads `g`: the whole cell lies in the
    /// material when it is negative.
    fn high_strict(&self, cell: &Cell<T>) -> T {
        match self {
            Self::Sheet { slack, .. } => self.high(cell) + *slack + *slack,
            _ => self.high(cell),
        }
    }

    /// [`Self::high`] over a rectangle of a sheet, for a sheet bound read
    /// in its own sheet ([`Self::frame`]); `None` for any other.
    fn high_in_sheet(&self, rect: Rect<T>) -> Option<T> {
        match self {
            Self::Sheet { f, slack, .. } => Some(f.range(rect).1 - *slack),
            _ => None,
        }
    }

    /// The sheet a sheet bound is a function of; `None` for any other.
    fn frame(&self) -> Option<geom::Line<T>> {
        match self {
            Self::Sheet { axis, .. } => Some(*axis),
            _ => None,
        }
    }

    /// A lower bound of `g` over a rectangle of the sheet about `(o, a)`,
    /// for a sheet bound about that same sheet; `None` for any other.
    fn low_in_sheet(&self, rect: Rect<T>) -> Option<T> {
        match self {
            Self::Sheet { f, slack, .. } => Some(f.range(rect).0 - *slack),
            _ => None,
        }
    }
}

/// **A surface's own signed distance**, 1-Lipschitz and zero on the
/// surface: exact for a plane, a cylinder, a sphere and a ring torus;
/// for a cone, `ρ·cos α − |z|·sin α`, zero on both nappes. `None` for a
/// surface with no closed form here (a spindle sheet, NURBS, an
/// approximating surface).
///
/// Every torus read here is a ring torus (`R > r`): a stored face's by
/// its ring ([`geom::RingTorus`]), and a band's by predicate 3 (the
/// spine's radius exceeds the ball's).
/// On a spindle sheet `|(ρ − R, z)| − r` would be no distance off the
/// lemon near its apexes.
fn surface_distance<T: Real>(s: &Surface<T>, x: Point3<T>) -> Option<T> {
    match s {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            Some((x - origin).dot(normal.normalize()))
        }
        Surface::Cylinder { radius, .. } => Some(sheet_of(s.axis_line()?, x).0 - radius.get()),
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            Some((x - center).norm() - radius.get())
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (rho, z) = sheet_of(cone.apex_frame().axis_line(), x);
            Some(rho * slope.cos() - z.abs() * slope.sin())
        }
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (rho, z) = sheet_of(s.axis_line()?, x);
            Some(((rho - major_radius).powi(2) + z.powi(2)).sqrt() - minor_radius)
        }
        // A spheroid's distance is the root of a quartic.
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => None,
    }
}

/// The range over `cell` of a surface's own signed distance
/// ([`surface_distance`]), read about the surface's own axis or centre;
/// `None` with no closed form. Not `geom_brep`'s implicit enclosure:
/// that one encloses a residual rather than a 1-Lipschitz distance,
/// refuses cones and tori, and runs only at a certified scalar, where
/// this meter replays at every `T`.
fn surface_range<T: Real>(s: &Surface<T>, cell: &Cell<T>) -> Option<(T, T)> {
    Some(match s {
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            let f = surface_distance(s, cell.c)?;
            let w = cell.spread(normal.normalize());
            (f - w, f + w)
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            (
                nearest(center, cell) - radius.get(),
                corner_max(cell.lo, cell.hi, |x| (x - center).norm()) - radius.get(),
            )
        }
        _ => {
            let (f, axis) = sheet_fn_own(s)?;
            f.range(sheet_box(axis, cell))
        }
    })
}

/// A cylinder's, a cone's or a torus's own distance as a sheet function
/// about its own axis, with that axis: a cone's from its apex.
fn sheet_fn_own<T: Real>(s: &Surface<T>) -> Option<(SheetFn<T>, geom::Line<T>)> {
    let one = T::one();
    let f = match s {
        Surface::Cylinder { radius, .. } => SheetFn::Line {
            alpha: one,
            beta: T::zero(),
            gamma: -radius.get(),
        },
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let own = SheetFn::Cone {
                q: T::zero(),
                cos: slope.cos(),
                sin: slope.sin(),
                sigma: one,
            };
            return Some((own, cone.apex_frame().axis_line()));
        }
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            SheetFn::Circle {
                p: major_radius,
                q: T::zero(),
                r: minor_radius,
                sigma: one,
            }
        }
        _ => return None,
    };
    Some((f, s.axis_line()?))
}

/// **A surface's distance read in the sheet about the unit axis `a`
/// through `o`**, with the slack that makes it an enclosure: a sheet
/// function `f` and `δ` with `|d(x) − f(ρ(x), z(x))| ≤ δ` for every `x`
/// in the box `(lo, hi)`, `d` the surface's own signed distance. The
/// slack is the surface's departure from a surface of revolution about
/// `(o, a)`: a reference point's distance from the axis, and its own
/// axis's tilt (the chord `|â − ±a|`) levered from there over the box.
/// A cone, a sphere and a torus are read at their anchor; a plane and a
/// cylinder at the foot of the box's centre on the plane or the axis,
/// since the origin they store may be anywhere on it. `None` for a
/// surface with no closed form here.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn sheet_fn<T: Decide + Bounds>(
    s: &Surface<T>,
    axis @ geom::Line { dir: a, .. }: geom::Line<T>,
    (lo, hi): (Point3<T>, Point3<T>),
) -> Option<(SheetFn<T>, T)> {
    let tilt = |b: Vec3<T>| tilt(b, a.get());
    let one = T::one();
    let off_axis = |p: Point3<T>| sheet_of(axis, p);
    let lever = |p: Point3<T>| corner_max(lo, hi, |x| (x - p).norm());
    let centre = lo.mid(hi);
    Some(match s {
        Surface::Plane {
            frame: carrier_frame,
            ..
        } => {
            let normal = carrier_frame.axis();
            let n = normal.normalize();
            let foot = s.frame()?.foot(centre);
            // Either sign encloses, the slack being the chord to it, so a
            // plane parallel to the axis takes one by decision.
            let sg = if certified_hi(n.dot(a.get())) < 0.0 {
                -one
            } else {
                one
            };
            let (_, z) = off_axis(foot);
            (
                SheetFn::Line {
                    alpha: T::zero(),
                    beta: sg,
                    gamma: -sg * z,
                },
                (n - a.get() * sg).norm() * lever(foot),
            )
        }
        Surface::Cylinder { frame, radius, .. } => {
            let axis = frame.axis();
            let foot = s.axis_line()?.foot(centre);
            (
                SheetFn::Line {
                    alpha: one,
                    beta: T::zero(),
                    gamma: -radius.get(),
                },
                off_axis(foot).0 + tilt(axis) * lever(foot),
            )
        }
        Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            let (rho, z) = off_axis(center);
            (
                SheetFn::Circle {
                    p: T::zero(),
                    q: z,
                    r: radius.get(),
                    sigma: one,
                },
                rho,
            )
        }
        Surface::Cone(cone) => {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis());
            let (rho, z) = off_axis(apex);
            (
                SheetFn::Cone {
                    q: z,
                    cos: slope.cos(),
                    sin: slope.sin(),
                    sigma: one,
                },
                rho + T::from_f64(1.5) * tilt(axis) * lever(apex),
            )
        }
        Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (frame.origin(), frame.axis());
            let (rho, z) = off_axis(center);
            (
                SheetFn::Circle {
                    p: major_radius,
                    q: z,
                    r: minor_radius,
                    sigma: one,
                },
                rho + tilt(axis) * major_radius,
            )
        }
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => return None,
    })
}

/// A lower bound over `cell` of the distance from a face's surface: no
/// point of the surface lies in the cell when it is positive. `None`
/// with no closed form.
fn off_surface<T: Real>(s: &Surface<T>, cell: &Cell<T>) -> Option<T> {
    let (lo, hi) = surface_range(s, cell)?;
    Some(lo.max(-hi))
}

/// One reach: its bounds, the bounds a point must satisfy to lie in the
/// band's own material (`core`, empty when the bounds are not the
/// band's exactly), its box, the chain it belongs to, the sheet its
/// bounds are all functions of (a circular reach's), and the stored
/// surfaces of the supports whose sides bound it — a face on one of them
/// lies on that side's zero set, which is the reach's boundary and never
/// its inside.
struct Stretch<T: Real> {
    bounds: Vec<Tagged<T>>,
    core: Vec<Bound<T>>,
    lo: Point3<T>,
    hi: Point3<T>,
    chain: usize,
    sheet: Option<geom::Line<T>>,
    sides: Vec<SurfaceKey>,
    /// The blend surface the band mints over this reach (the cylinder,
    /// the torus, the strip, the corner ball, the patch plane).
    surface: Surface<T>,
    /// Per support, the region whose points of that support the band
    /// replaces. For a straight link: within the chord from the edge to
    /// the support's trimline of the edge itself, between the planes and
    /// stations the band ends at, and on the trimline's side of the edge
    /// where the face comes back across it. That is the support's strip
    /// where [`screened`] reads no other vertex of the face there, a
    /// reading of vertices and not edges
    /// (`work/band/the-strip-screen-reads-a-supports-vertices-not-its-edges.md`).
    /// For a circular link, the disk of that chord about the edge in the
    /// meridian sheet; for a uniform corner patch, its bounds but the
    /// supports' sides, and for a mixed one its bounds but that
    /// support's own side.
    replaces: Vec<(FaceKey, Vec<Bound<T>>)>,
    /// The bounds that confine `surface` to the patch the band mints,
    /// where they are not simply the reach's own but the band's
    /// (a chamfer corner's triangle of feet).
    confine: Option<Vec<Bound<T>>>,
    /// Every chain this reach belongs to: its link's, or every chain at
    /// a corner patch's vertex.
    chains: Vec<usize>,
    /// The faces this reach does not meter by key, sorted: a link's,
    /// its chain's supports and the faces its own window ends in (a
    /// plane it is capped by, or a corner patch's support, which
    /// [`straight_reach`] records as it builds the ends; a circular
    /// link's window has none); a corner patch's, the faces at its
    /// vertex.
    skip: Vec<FaceKey>,
    /// The cross-section's reach from its spine point: the scale a
    /// sheet bound's slack is weighed against ([`metered`]).
    width: T,
    /// A straight link's edge and unit spine direction, which its
    /// prism reading takes ([`prism_inside`]).
    spine: Option<(EdgeKey, Vec3<T>)>,
    /// Per plane support of a straight link with an exact core, the
    /// core less that support's side, in which a cup on the support's
    /// strip is read ([`prism_inside`]).
    strips: Vec<StripCore<T>>,
}

/// The core of a straight link less one plane support's side.
struct StripCore<T: Real> {
    support: FaceKey,
    /// The support's unit normal `ν`.
    normal: Vec3<T>,
    bounds: Vec<Bound<T>>,
    /// Whether every one of `bounds` is convex.
    convex: bool,
    /// Where the one bound of `bounds` that is not convex is the outside
    /// of a tube along the spine (a fillet's ball), the closed half-space
    /// through its axis, normal to `ν`, on the support's foot's side:
    /// within it each line along `ν` meets each set of the core's points
    /// deeper than any `δ` in a segment.
    along: Option<Bound<T>>,
}

impl<T: Real> Stretch<T> {
    /// This reach on the value channel, where its cells are read.
    fn projected(&self) -> Stretch<T::Value> {
        let Self {
            bounds,
            core,
            lo,
            hi,
            chain,
            sheet,
            sides,
            surface,
            replaces,
            confine,
            chains,
            skip,
            width,
            spine,
            strips,
        } = self;
        Stretch {
            bounds: bounds
                .iter()
                .map(|(role, b)| (*role, b.projected()))
                .collect(),
            core: core.projected(),
            lo: lo.projected(),
            hi: hi.projected(),
            chain: *chain,
            sheet: sheet.projected(),
            sides: sides.clone(),
            surface: surface.projected(),
            replaces: replaces
                .iter()
                .map(|(face, b)| (*face, b.projected()))
                .collect(),
            confine: confine.projected(),
            chains: chains.clone(),
            skip: skip.clone(),
            width: width.projected(),
            spine: spine.as_ref().map(|(edge, tau)| (*edge, tau.projected())),
            strips: strips.iter().map(StripCore::projected).collect(),
        }
    }
}

impl<T: Real> StripCore<T> {
    /// This core on the value channel ([`Stretch::projected`]).
    fn projected(&self) -> StripCore<T::Value> {
        let Self {
            support,
            normal,
            bounds,
            convex,
            along,
        } = self;
        StripCore {
            support: *support,
            normal: normal.projected(),
            bounds: bounds.projected(),
            convex: *convex,
            along: along.projected(),
        }
    }
}

/// The outward normal of `face` at `p`, or the body's refusal.
fn normal_at<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
) -> Result<Vec3<T>, BlendError> {
    outward(body, face, p).map_err(|miss| surface_missed(face, "a face the band reach reads", miss))
}

fn surface_of<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<Surface<T>, BlendError> {
    body.face_surface(face)
        .cloned()
        .map_err(|miss| surface_missed(face, "a face's stored surface", miss))
}

fn surface_key<T: Decide>(body: &Body<T>, face: FaceKey) -> Result<SurfaceKey, BlendError> {
    body.get_face(face)
        .map(|f| f.surface)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a face's stored surface"))
}

fn point_of<T: Decide>(body: &Body<T>, v: VertexKey) -> Result<Point3<T>, BlendError> {
    super::surgery::point_of(body, v)
        .ok_or_else(|| unresolved(EntityId::Vertex(v), "a chain vertex's point"))
}

fn point_value<T: Decide>(body: &Body<T>, v: VertexKey) -> Result<Point3<T::Value>, BlendError> {
    Ok(point_of(body, v)?.map(Real::without_tangent))
}

/// A carrier and its range.
type Ranged<T> = (Curve3<T>, T, T);

/// An edge's carrier and its range, on the value channel.
fn carrier_value<T: Decide>(body: &Body<T>, edge: EdgeKey) -> Result<Ranged<T::Value>, BlendError> {
    let (c, t0, t1) = carrier_of(body, edge)?;
    Ok((c.projected(), t0.without_tangent(), t1.without_tangent()))
}

fn faces_at<T: Decide>(body: &Body<T>, v: VertexKey) -> Result<Vec<FaceKey>, BlendError> {
    body.faces_of_vertex(v)
        .ok_or_else(|| unwalked(EntityId::Vertex(v), "a chain vertex's face fan"))
}

/// **The point of `curve` nearest `p`** ([`Curve3::nearest`]: a band's
/// trimline or spine), the foot a station's sector is drawn through, or
/// the station's refusal at `at` where there is none: a circle every
/// point of which is equally near `p` ([`Nearest::Every`]), where every
/// point is a foot and no sector through one is the band's; and a
/// carrier with no closed-form nearest point ([`Nearest::Unread`]).
fn foot_on<T: Decide>(
    curve: &Curve3<T>,
    p: Point3<T>,
    at: EntityId,
) -> Result<Point3<T>, BlendError> {
    match curve.nearest(p, T::zero()) {
        Nearest::At(t) => Ok(curve.eval(t)),
        Nearest::Every { .. } => Err(disagrees(
            at,
            "a link's edge point lies on its trimline or spine circle's axis, where every point of the circle is its foot",
        )),
        Nearest::Unread => Err(disagrees(
            at,
            "a link's trimline is neither a line nor a circle",
        )),
    }
}

/// The mean of some points.
fn centroid<T: Real>(pts: &[Point3<T>]) -> Point3<T> {
    let sum = pts
        .iter()
        .fold(Vec3::new(T::zero(), T::zero(), T::zero()), |s, p| {
            s + (*p - Point3::origin())
        });
    Point3::origin() + sum / T::integer(pts.len())
}

/// **The side of a link's support its band lies on**, of the support's
/// own chart: the ball's, which is the material's on a convex link and the
/// void's on a concave one ([`ball_side`]). It is read off the link's
/// verdict and the face's stored sense, never off a sampled point: a wedge
/// between two curved supports may be thinner than either bends, and the
/// mean of points of its band then lies outside it.
fn support_side<T: Decide>(
    body: &Body<T>,
    convexity: Convexity,
    face: FaceKey,
) -> Result<geom_brep::SurfaceSide, BlendError> {
    let sense = body
        .get_face(face)
        .map(|d| d.sense)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a band's support"))?;
    Ok(ball_side(convexity, sense))
}

/// The side bound of one support in space: its signed distance, negative
/// on the `side` the band lies on. A plane's is affine, so it is exact
/// over a cell.
fn side<T: Decide>(s: &Surface<T>, side: geom_brep::SurfaceSide) -> Option<Bound<T>> {
    weighted(s, sided(side, T::one()))
}

/// The side bound of a surface in space on which the point `q` lies: for a
/// surface that no ball rolls on, whose side only a point says.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn side_of_point<T: Decide + Bounds>(s: &Surface<T>, q: Point3<T>) -> Option<Bound<T>> {
    weighted(s, -sign(surface_distance(s, q)?))
}

/// A surface's signed distance times `w`, `|w| = 1`; `None` where it has no
/// closed form.
fn weighted<T: Decide>(s: &Surface<T>, w: T) -> Option<Bound<T>> {
    Some(match s {
        Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            let n = normal.normalize() * w;
            Bound::Affine {
                n,
                d: (origin - Point3::origin()).dot(n),
            }
        }
        Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => return None,
        _ => Bound::Side { s: s.clone(), w },
    })
}

/// The half-space through `o` normal to `n`, positive on the side away
/// from `inside`.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn half_space<T: Decide + Bounds>(o: Point3<T>, n: Vec3<T>, inside: Point3<T>) -> Bound<T> {
    let n = n.normalize();
    let n = n * -sign((inside - o).dot(n));
    Bound::Affine {
        n,
        d: (o - Point3::origin()).dot(n),
    }
}

/// **The premise [`Stretch::replaces`] stands on, metered**: the strip
/// of `face` a link's band replaces holds no vertex of `face` but the
/// request's own (`ends`). `region` over-covers the strip on both sides
/// of the edge; `across`, where the link has one, is the side of the
/// edge's line the strip lies on, set back by a sliver. A vertex
/// definitely inside both is a boundary feature of the support within
/// the band's setback, and refuses as predicate 2 does
/// ([`face_clearance_margin`]): its margin the vertex's depth inside
/// them, its gap `gap(p)`, its distance from the edge's line. Most such
/// features refuse before this: the battery's support screen reads one
/// within the setbacks of a sample, on either side of the edge, and the
/// surgery's closed-form strip meter one of a plane–plane link's planar
/// support between the screen's samples. A ruled link's planar support
/// has no strip meter, so a vertex there between the samples refuses
/// here. A feature across the edge's line, which the band never
/// reaches, is clear. A ring the request takes (`taken`: a cup's mouth
/// read inside a strip, [`TakenRing`]) leaves the face before its strip
/// is carved, and is not read.
///
/// Returns whether `region` alone is vacant: no vertex of `face` but
/// the request's possibly inside it. That is a reading of the face's
/// vertices, not its edges: a curved edge can cross `region` with both
/// its ends outside
/// (`work/band/the-strip-screen-reads-a-supports-vertices-not-its-edges.md`).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[must_use = "the vacancy decides whether a straight strip keeps both sides"]
fn screened<T: Decide + Bounds>(
    body: &Body<T>,
    (ends, taken): (&[VertexKey], &[LoopKey]),
    face: FaceKey,
    region: &[Bound<T>],
    across: Option<&Bound<T>>,
    gap: impl Fn(Point3<T>) -> T,
    band: Band,
) -> Result<bool, BlendError> {
    let f = body
        .face(face)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a support the band replaces"))?;
    let mut vacant = true;
    let kept = f
        .loops()
        .filter(|(lp, _, role)| role.is_outer() || !taken.contains(lp));
    for (lp, _, _) in kept {
        let vertices = body
            .loop_vertices(lp)
            .ok_or_else(|| unwalked(EntityId::Loop(lp), "a support's cycle"))?;
        for v in vertices {
            if ends.binary_search(&v).is_ok() {
                continue;
            }
            let p = point_of(body, v)?;
            let Some(depth) = region.iter().map(|b| b.at(p)).reduce(|m, g| m.max(g)) else {
                continue;
            };
            vacant &= certified_lo(depth) >= 0.0;
            let depth = across.map_or(depth, |b| depth.max(b.at(p)));
            if sure_below(VERTEX_INSIDE, depth, band) {
                face_clearance_margin(face, depth, gap(p), None, false, band)?;
            }
        }
    }
    Ok(vacant)
}

/// The geometry of one link at its middle station: the edge point, the
/// two feet, and the spine point with the ball's radius (`None` for a
/// chamfer).
struct Station<T: Real> {
    p: Point3<T>,
    fa: Point3<T>,
    fb: Point3<T>,
    c: Option<(Point3<T>, T)>,
}

impl<T: Real> Station<T> {
    /// A point on the band's side of its supports: the mean of the edge
    /// point and the two feet. A fillet's ball may hold it, which the band's
    /// material is outside of ([`Self::within`]).
    fn inside(&self) -> Point3<T> {
        centroid(&[self.p, self.fa, self.fb])
    }

    /// A point inside the band's material: half way from the edge point to
    /// the ball, along the line to its centre, or a chamfer's
    /// [`Self::inside`].
    fn within(&self) -> Point3<T> {
        let Some((c, r)) = self.c else {
            return self.inside();
        };
        let to = c - self.p;
        let far = to.norm();
        self.p + to * ((far - r) / (far + far))
    }
}

fn station<T: Decide, S: LinkSite>(
    link: &Link<T, EdgeBlend<T>, S>,
    p: Point3<T>,
) -> Result<Station<T>, BlendError> {
    let at = link.meet().entity();
    let fa = foot_on(&link.blend.trim_a.0, p, at)?;
    let fb = foot_on(&link.blend.trim_b.0, p, at)?;
    let c = match link.blend.surface {
        Surface::Cylinder { radius, .. } => link
            .blend
            .surface
            .axis_line()
            .map(|axis| (axis.foot(p), radius.get())),
        Surface::Torus { frame, ring } => {
            let spine = Curve3::Circle(geom::Circle::new(frame, ring.major()));
            Some((foot_on(&spine, p, at)?, ring.minor_radius()))
        }
        _ => None,
    };
    Ok(Station { p, fa, fb, c })
}

/// What the reach reads of a request: its chains, its contacts' links,
/// and the mixed corners, the turns and the corners with a round rim
/// predicate 6 admitted.
type Request<'a, T> = (
    &'a [Chain<T>],
    &'a [[ContactLink<T>; 2]],
    &'a [MixedVertex],
    &'a [Turn<T>],
    &'a [RoundCorner<T>],
);

/// **Where a straight link's window ends**: at a vertex of its edge, or
/// at an end of a contact's touch line, where it runs into the two
/// pieces' caps.
#[derive(Clone, Copy)]
enum WindowEnd<T: Real> {
    Vertex {
        v: VertexKey,
        edge: EdgeKey,
    },
    Contact {
        point: Point3<T>,
        caps: [FaceKey; 2],
    },
}

/// What a straight link's two ends may be besides a corner patch: the
/// request's chain ends, the rings it takes, the junctions onto a link
/// on other supports, the mixed turns, the turns, and the walls at those
/// ([`WallNear`]).
type LinkEnds<'a, T> = (
    &'a [VertexKey],
    &'a [LoopKey],
    &'a [VertexKey],
    &'a [MixedCut<T>],
    &'a [Turn<T>],
    &'a [WallNear<T>],
);

/// **The reach of one straight link** (module docs): the cross-section
/// prism over the edge's window.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[allow(clippy::too_many_arguments)] // two call sites, each a link's own window.
fn straight_reach<T: Decide + Bounds, S: LinkSite>(
    body: &Body<T>,
    link: &Link<T, EdgeBlend<T>, S>,
    ends_at: [WindowEnd<T>; 2],
    st: &Station<T>,
    corners: &[(VertexKey, Vec<PatchEnd<T>>)],
    (request, taken, sections, cut, turns, walls): LinkEnds<'_, T>,
    chain: usize,
    band: Band,
) -> Result<Stretch<T>, BlendError> {
    let point = |here: &WindowEnd<T>| match *here {
        WindowEnd::Vertex { v, .. } => point_of(body, v),
        WindowEnd::Contact { point, .. } => Ok(point),
    };
    let (start, end) = (point(&ends_at[0])?, point(&ends_at[1])?);
    let tau = UnitVec3::along(end - start);
    let mut cross = Vec::new();
    let mut sides = Vec::new();
    let mut exact = true;
    for f in [link.face_a, link.face_b] {
        let s = surface_of(body, f)?;
        exact &= matches!(s, Surface::Plane { .. });
        if let Some(b) = side(&s, support_side(body, link.convexity, f)?) {
            cross.push((Role::Side(f), b));
            sides.push(surface_key(body, f)?);
        }
    }
    let reach = match st.c {
        Some((c, r)) => {
            // The sector: the plane through the spine and each foot, on
            // P's side.
            for f in [st.fa, st.fb] {
                let w = geom::Line::chord(c, f).0.offset(st.p);
                cross.push((Role::Other, half_space(c, w, st.p)));
            }
            let reach = (st.p - c).norm();
            cross.push((
                Role::Band,
                Bound::Tube {
                    axis: geom::Line {
                        origin: c,
                        dir: tau,
                    },
                    r,
                    inside: false,
                },
            ));
            cross.push((
                Role::Disk,
                Bound::Tube {
                    axis: geom::Line {
                        origin: c,
                        dir: tau,
                    },
                    r: reach,
                    inside: true,
                },
            ));
            reach
        }
        None => {
            // The chamfer strip's plane, on P's side.
            cross.push((
                Role::Band,
                half_space(st.fa, (st.fb - st.fa).cross(tau.get()), st.p),
            ));
            (st.fa - st.p).norm().max((st.fb - st.p).norm())
        }
    };
    // How far the cross-section runs from the edge: to its farther foot.
    // Over a curved support that is farther than the ball's centre stands.
    let run = (st.fa - st.p).norm().max((st.fb - st.p).norm());
    // The window along the spine. The plane of the face each end runs
    // into bounds the band (module docs, a mitre's included), and the
    // window widens by the run of the cross-section along that plane;
    // at a corner patch it ends at the patch: the plane through the
    // ball's centre normal to the edge (the chamfer's feet).
    let mut ends = Vec::new();
    let mut core: Vec<Bound<T>> = cross.iter().map(|(_, b)| b.clone()).collect();
    let mut caps = Vec::new();
    let mut skip = Vec::new();
    for (idx, here) in ends_at.iter().enumerate() {
        let pv = point(here)?;
        // The band runs from every plane it ends in here toward the
        // edge's other end, which is the side of each it lies on. No
        // mean of the cross-section will do: a plane that leans over a
        // short edge has the feet of its middle station behind it. Nor
        // will that end itself, where a plane crosses the edge's line
        // past the edge.
        let away = [end - start, start - end][idx];
        let vertex = match *here {
            WindowEnd::Vertex { v, edge } => Some((v, edge)),
            WindowEnd::Contact { .. } => None,
        };
        // The faces the window runs into here: a vertex's fan, or the two
        // caps a contact's end runs into.
        let faces_here: Vec<FaceKey> = match *here {
            WindowEnd::Vertex { v, .. } => faces_at(body, v)?,
            WindowEnd::Contact { caps, .. } => {
                let mut caps = caps.to_vec();
                caps.dedup();
                caps
            }
        };
        let at = vertex.map_or(link.meet().entity(), |(v, _)| EntityId::Vertex(v));
        // At a junction onto a link on other supports the band runs on
        // into that link's: this link's material ends in the section
        // plane through the vertex, normal to the spine, which the two
        // bands share.
        if let Some((v, _)) = vertex
            && sections.contains(&v)
        {
            let cap = half_space(pv, tau.get(), pv + away);
            core.push(cap.clone());
            caps.push((Role::Other, cap));
            for &f in &faces_here {
                if f != link.face_a && f != link.face_b {
                    skip.push(f);
                }
            }
            let sv = (pv - start).dot(tau.get());
            ends.push((sv, sv, sv, sv));
            continue;
        }
        // At a mixed turn the near band is cut off in the far band's
        // strip plane, its material and its strips wholly past that
        // plane's run across the section.
        if let Some((v, edge)) = vertex
            && let Some(c) = cut.iter().find(|c| c.vertex == v && c.near == edge)
        {
            let n = c.normal.normalize();
            // The far strip's plane holds the odd edge, square to `E`
            // which holds the near edge, so it runs along the near edge
            // only at a dihedral of 0 or π at the odd edge, which predicate
            // 5's definite wedge rules out.
            let Some(along) = crossing(n, tau.get()) else {
                return Err(BlendError::SurgeryInvariant {
                    at: EntityId::Vertex(v),
                    detail: "a mixed turn's near edge runs along the far strip's plane, which \
                             the odd edge's definite wedge rules out before the reach is read",
                });
            };
            let cap = half_space(c.origin, n, c.origin + away);
            core.push(cap.clone());
            caps.push((Role::Other, cap));
            for &f in &faces_here {
                if f != link.face_a && f != link.face_b {
                    skip.push(f);
                }
            }
            let sc = geom::plane_offset(start, tau.get(), pv) + (c.origin - pv).dot(n) / along;
            let pad = run * (n.cross(tau.get()).norm() / along.abs());
            let inner = if idx == 0 { sc + pad } else { sc - pad };
            ends.push((inner, inner, sc - pad, sc + pad));
            continue;
        }
        let patch = match vertex.and_then(|(v, edge)| {
            corners
                .iter()
                .find(|(cv, _)| *cv == v)
                .map(|(_, ends)| (ends, edge))
        }) {
            Some((ends, edge)) => Some(ends.iter().find(|e| e.edge == edge).ok_or_else(|| {
                disagrees(
                    at,
                    "a corner patch's reach ends no window of a link at its vertex",
                )
            })?),
            None => None,
        };
        // At a turn beside a round rim the window ends at the edge's own end,
        // and [`turn_reach`] takes it from there.
        if let Some((v, edge)) = vertex
            && let Some(t) = turns
                .iter()
                .find(|t| t.vertex == v && t.meet.seam.is_some())
            && let Some(other) = t.meet.trihedron.other_of(edge)
        {
            exact = false;
            let wall = t
                .meet
                .trihedron
                .others
                .into_iter()
                .find(|f| *f != other)
                .ok_or_else(|| disagrees(at, "a turn's two other faces"))?;
            skip.push(wall);
            if let Some(near) = walls.iter().find(|w| w.at == (v, wall)) {
                caps.push((Role::Other, near.bound.clone()));
            }
            let station = |x: Point3<T>| geom::plane_offset(start, tau.get(), x);
            let sv = station(pv);
            ends.push((sv, sv, sv, sv));
            continue;
        }
        let mut pad = T::zero();
        for &f in &faces_here {
            if f == link.face_a || f == link.face_b {
                continue;
            }
            let n = normal_at(body, f, pv)?;
            let cap = half_space(pv, n, pv + away);
            core.push(cap.clone());
            // At a round wall (a corner with a round rim) the plane is the
            // wall's tangent at the vertex. Where the wall bends into the
            // solid the core runs past it, over no material, and where it
            // bends away the core stops short of it. So what the core holds
            // of the material is the band's either way.
            if patch.is_none() {
                // Predicate 6 read the end's three normals independent
                // (`BlendDecision::CornerIndependence`, levered at the size), so
                // the end face's plane crosses the spine.
                let Some(along) = crossing(n, tau.get()).map(|a| a.abs()) else {
                    return Err(BlendError::SurgeryInvariant {
                        at,
                        detail: "a straight band's window ends in a plane along its spine, \
                                 which predicate 6 refuses (DependentNormals) before the \
                                 reach is read",
                    });
                };
                // The face lies on its cap, the reach's boundary, only
                // when it is the plane the cap is: that is the licence
                // to skip it.
                if !matches!(surface_of(body, f)?, Surface::Plane { .. }) {
                    return Err(BlendError::SurgeryInvariant {
                        at: EntityId::Face(f),
                        detail: "a straight band's window ends in a curved face, which the \
                                 battery refuses (END_FACE_CURVED) before the reach is read",
                    });
                }
                // The face that a turn's two edges share lies under the other
                // wall where the band takes, and over it where it fills. At a
                // corner that points in, this edge leaves the vertex on that
                // wall's other side, whose plane then bounds nothing of the
                // band: it ends at the edge's own end, and what it takes past
                // that is [`turn_reach`]'s. So it is read unless the edge
                // certainly leaves on the face's side.
                let leaves = (if idx == 0 { end - start } else { start - end }).dot(n);
                let past = match link.convexity {
                    Convexity::Convex => leaves,
                    Convexity::Concave => -leaves,
                };
                if vertex.is_some_and(|(v, _)| turns.iter().any(|t| t.vertex == v))
                    && certified_hi(past) >= 0.0
                {
                    skip.push(f);
                    continue;
                }
                caps.push((Role::Other, cap));
                // At a mitre that points out the band ends where the other's
                // begins, in the mitre's plane: the two sections are alike
                // and cross in that plane alone, so on its own side each band
                // is the deeper of the two, and holds whatever the other
                // takes there. It ends square to its edge at the
                // edge's end: what stands past that stands over the other
                // edge. Past both ends stands only what a third edge that
                // leans brings there, between the vertex and the bands' foot
                // on it. At an overrun, or a cut-off, the band runs on in the
                // plane that ends it, as far as its cross-section goes there.
                let turn = turns
                    .iter()
                    .find(|t| vertex.is_some_and(|(v, _)| t.vertex == v))
                    .filter(|t| !cut.iter().any(|c| c.vertex == t.vertex));
                let past_end = match turn {
                    Some(t) if t.overrun().is_none() && points_out(body, t, link.convexity)? => {
                        let across = (t.meet.crossing - pv).cross(t.foot - pv);
                        let on = if idx == 0 { end } else { start };
                        caps.push((Role::Other, half_space(pv, across, on)));
                        let out = if idx == 0 { -tau.get() } else { tau.get() };
                        (t.foot - pv).dot(out).max(T::zero())
                    }
                    _ => run * (n.cross(tau.get()).norm() / along),
                };
                pad = pad.max(past_end);
            }
            skip.push(f);
        }
        let sv = geom::plane_offset(start, tau.get(), pv);
        ends.push(match patch {
            // The band ends at the patch, between its window's stations,
            // and is its own material from its core's farthest station
            // from the vertex on.
            Some(end) => {
                let at = |x: &Point3<T>| geom::plane_offset(start, tau.get(), *x);
                let span = |pts: &[Point3<T>]| {
                    let first = pts.first().map_or(sv, at);
                    pts.iter()
                        .map(at)
                        .fold((first, first), |(l, h), x| (l.min(x), h.max(x)))
                };
                let (lo, hi) = span(&end.window);
                let (near, far) = span(&end.core);
                let core = if idx == 0 { far } else { near };
                (core, core, lo, hi)
            }
            // Ended by the plane it runs into: the cross-section within
            // that plane is the band's material across the whole pad.
            None => (sv - pad, sv + pad, sv - pad, sv + pad),
        });
    }
    let s0 = geom::plane_offset(Point3::origin(), tau.get(), start);
    let window = |lo: T, hi: T| {
        [
            (
                Role::Other,
                Bound::Affine {
                    n: -tau.get(),
                    d: -(s0 + lo),
                },
            ),
            (
                Role::Other,
                Bound::Affine {
                    n: tau.get(),
                    d: s0 + hi,
                },
            ),
        ]
    };
    let w_lo = ends[0].2.min(ends[1].2);
    let w_hi = ends[0].3.max(ends[1].3);
    // Each end at its own station: at a corner patch the core stops where
    // the patch's material may start, however far the other end's plane
    // leans past it.
    let within = window(ends[0].0, ends[1].1);
    core.extend(within.iter().map(|(_, b)| b.clone()));
    // The core opens with the cross-section's bounds, in `cross`'s order.
    let mut strips = Vec::new();
    let pairs = [(link.face_a, st.fa), (link.face_b, st.fb)];
    for (f, foot) in pairs.into_iter().filter(|_| exact) {
        let Some(i) = cross.iter().position(|(role, _)| *role == Role::Side(f)) else {
            continue;
        };
        let Surface::Plane { frame, .. } = surface_of(body, f)? else {
            continue;
        };
        let normal = frame.axis();
        let normal = normal.normalize();
        let mut bounds = core.clone();
        bounds.remove(i);
        let mut bent = bounds.iter().filter(|b| !b.convex());
        let along = match (bent.next(), bent.next()) {
            (
                Some(Bound::Tube {
                    axis: geom::Line { origin: o, .. },
                    inside: false,
                    ..
                }),
                None,
            ) => Some(half_space(*o, normal, foot)),
            _ => None,
        };
        strips.push(StripCore {
            support: f,
            normal,
            convex: bounds.iter().all(Bound::convex),
            bounds,
            along,
        });
    }
    let mut bounds = cross;
    bounds.extend(caps.iter().cloned());
    bounds.extend(window(w_lo, w_hi));
    // Per support, the strip as far as the band runs: past the plane it
    // ends in, or the station where a patch takes over, the face may go
    // on (across a slot) where no band replaces it. The slab of twice the
    // boxes' pad past each end takes no more of the face than a sliver below the meter's reach, and holds a
    // cell straddling an end only where the edge runs along an axis.
    // Across the edge's line the face may come back (a peninsula of
    // its own cycle) where no band replaces it either: where `screened`
    // finds a vertex there, the strip is the trimline's side of the line
    // alone, set back by the same slab; where it finds none, the strip
    // keeps both sides, which hold a cell straddling the line at any
    // orientation. That reads vertices alone (`screened`).
    let mut replaces = Vec::new();
    for (f, foot) in [(link.face_a, st.fa), (link.face_b, st.fb)] {
        let chord = (foot - st.p).norm();
        let slab = FaceBoxes::pad_width(band)
            .times(geom_core::lit!(2.0))
            .at::<T>();
        let tube = Bound::Tube {
            axis: geom::Line {
                origin: st.p,
                dir: tau,
            },
            r: chord,
            inside: true,
        };
        let mut b: Vec<Bound<T>> = caps
            .iter()
            .chain(&within)
            // The one end that is no plane is a round wall near a corner that
            // points out ([`walls_near`]). It bounds the face there too, so
            // no part of the face lies past it, inside the window.
            .filter_map(|(_, end)| match end {
                Bound::Affine { n, d } => Some(Bound::Affine {
                    n: *n,
                    d: *d + slab,
                }),
                _ => None,
            })
            .collect();
        b.push(tube.clone());
        let n = geom::Line {
            origin: st.p,
            dir: tau,
        }
        .offset(foot)
        .normalize();
        let across = half_space(st.p - n * slab, n, foot);
        let gap = |p: Point3<T>| tube.at(p) + chord;
        // A contact's support runs up to the touch line, where its own
        // boundary is: the replaced region takes the across half-space
        // unscreened, the smaller region a cell is cleared by.
        if matches!(link.meet(), Meet::Contact(_))
            || !screened(body, (request, taken), f, &b, Some(&across), gap, band)?
        {
            b.push(across);
        }
        replaces.push((f, b));
    }
    // The box: the spine's window, widened by the cross-section's reach
    // from its spine point (the edge point's for a chamfer).
    let axis_pt = st.c.map_or(st.p, |(c, _)| c);
    let base = geom::Line {
        origin: axis_pt,
        dir: tau,
    }
    .foot(start);
    let (a, b) = (base + tau.get() * w_lo, base + tau.get() * w_hi);
    Ok(Stretch {
        bounds,
        core: if exact { core } else { Vec::new() },
        lo: Point3::new(
            a.x.min(b.x) - reach,
            a.y.min(b.y) - reach,
            a.z.min(b.z) - reach,
        ),
        hi: Point3::new(
            a.x.max(b.x) + reach,
            a.y.max(b.y) + reach,
            a.z.max(b.z) + reach,
        ),
        chain,
        sheet: None,
        sides,
        surface: link.blend.surface.clone(),
        replaces,
        confine: None,
        chains: vec![chain],
        skip,
        width: reach,
        // A contact's band has no crease to consume a feature along: a
        // feature wholly inside it refuses (`Unclear::unconsumed_inside`).
        spine: match link.meet() {
            Meet::Edge(edge) => Some((edge, tau.get())),
            Meet::Contact(_) => None,
        },
        strips,
    })
}

/// **How far round a circular link's reach goes**: over the whole turn,
/// or over its arc's own window, whose ends at the vertices of `cut` are
/// the plane faces its band is cut off at.
#[derive(Clone, Copy)]
struct ArcWindow<'a, T: Real> {
    windowed: bool,
    cut: &'a [VertexKey],
    /// The vertices of `cut` where it meets other bands, at a turn or at a
    /// corner patch, and is cut off at no face.
    corners: &'a [VertexKey],
    /// The walls at the corners that point out ([`WallNear`]).
    walls: &'a [WallNear<T>],
}

/// The face a circular link's band runs into at an end, and its side where
/// it bounds the band's material.
type ArcCap<T> = (FaceKey, Option<Bound<T>>);

/// **The face a circular link's band runs into** at the vertex `v` of
/// `cut`: the plane it is cut off at, with its side of `mid`, or the other
/// wall of a corner where it meets other bands, which bounds it near the
/// vertex of a corner that points out ([`WallNear`]) and nowhere else: that
/// wall's carrier runs on past the wall, and part of the arc may lie on
/// either side of it. `None` where the band ends at no such face.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn arc_cap<T: Decide + Bounds>(
    body: &Body<T>,
    link: &Link<T>,
    arc: ArcWindow<'_, T>,
    v: VertexKey,
    mid: Point3<T>,
) -> Result<Option<ArcCap<T>>, BlendError> {
    if !arc.cut.contains(&v) {
        return Ok(None);
    }
    let cap = faces_at(body, v)?
        .into_iter()
        .find(|&f| f != link.face_a && f != link.face_b)
        .ok_or_else(|| disagrees(EntityId::Vertex(v), "a cut-off's end face"))?;
    let surface = surface_of(body, cap)?;
    if arc.corners.contains(&v) {
        let near = arc.walls.iter().find(|w| w.at == (v, cap));
        return Ok(Some((cap, near.map(|w| w.bound.clone()))));
    }
    let Surface::Plane { frame, .. } = surface else {
        return Err(BlendError::SurgeryInvariant {
            at: EntityId::Face(cap),
            detail: "a band about a circular rim is cut off at a curved face, which the \
                     battery refuses (END_FACE_CURVED) before the reach is read",
        });
    };
    let plane = half_space(frame.origin(), frame.axis(), mid);
    Ok(Some((cap, Some(plane))))
}

/// **The reach of one link about a circular spine**, over the whole
/// turn, every bound a function of the torus's own meridian sheet — or,
/// for a link read over its own arc ([`ArcWindow`]), one reach per piece
/// of the arc, each over its own wedge
/// ([`super::surgery::arc_wedges`]), whose union is the arc's window.
///
/// Where the arc is cut off, the wedge ends in the end face's own plane,
/// and that piece skips the face: the face lies on the piece's boundary.
/// Another piece meters it, since the plane runs on past the axis and may
/// pass through that piece's wedge.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn circular_reach<T: Decide + Bounds>(
    body: &Body<T>,
    link: &Link<T>,
    st: &Station<T>,
    (request, arc): (&[VertexKey], ArcWindow<'_, T>),
    chain: usize,
    band: Band,
) -> Result<Vec<Stretch<T>>, BlendError> {
    // The band's axis, the circle its cross-section revolves about (a
    // torus's spine, through the ball's centre, or a chamfer's rim,
    // through P), and how far the cross-section reaches from that circle.
    // The arm says which band it is; a torus with no spine point is a
    // station that disagrees with its own arm. A plane band's frame stands
    // on the axis, square to it.
    let axis_line = match &link.blend.surface {
        Surface::Plane { frame } => Some(frame.axis_line()),
        about => about.axis_line(),
    }
    .ok_or_else(|| {
        disagrees(
            EntityId::Edge(link.edge()),
            "a circular link's band has no axis",
        )
    })?;
    let axis = axis_line.dir;
    let ball =
        if link.arm.is_coaxial_torus() {
            Some(st.c.ok_or_else(|| {
                disagrees(EntityId::Edge(link.edge()), "a torus band's spine point")
            })?)
        } else {
            None
        };
    let (circle, reach) = match ball {
        Some((c, _)) => (c, (st.p - c).norm()),
        None => (st.p, (st.fa - st.p).norm().max((st.fb - st.p).norm())),
    };
    let center = axis_line.foot(circle);
    let big = (circle - center).norm();
    let meridian @ geom::Line { dir: a, .. } = canonical_axis(geom::Line {
        origin: center,
        dir: axis,
    });
    // A band of revolution about its own axis lies within `reach` of the
    // circle through its spine point: that tube's cover, which reads the
    // axis line alone, so any frame aimed along it places it.
    let (lo, hi) = RigidMotion::aimed(center, a)
        .ok()
        .and_then(|aimed| Cover::torus(&Frame::of_motion(&aimed), big, reach))
        .map(|c| c.box_in(&BoxAxes::World))
        .ok_or_else(|| {
            disagrees(
                EntityId::Edge(link.edge()),
                "a circular link's band is no finite tube about its axis",
            )
        })?;
    let sheet = |x: Point3<T>| sheet_of(meridian, x);
    let in_sheet = |f: SheetFn<T>, slack: T| Bound::Sheet {
        axis: meridian,
        f,
        slack,
    };
    let mut bounds = Vec::new();
    // The supports, read about the band's axis. Why each holds the whole
    // band is in "Why no bound cuts the band" above.
    let ps = sheet(st.p);
    let mut exact = link.start() == link.end();
    let mut sides = Vec::new();
    // The feet on the circles the band lies outside of, each with the
    // other foot: a chamfer's chords, below.
    let mut chords = Vec::new();
    for (f, foot, other) in [(link.face_a, st.fa, st.fb), (link.face_b, st.fb, st.fa)] {
        let s = surface_of(body, f)?;
        exact &= matches!(s, Surface::Plane { .. } | Surface::Cylinder { .. });
        let Some((g, slack)) = sheet_fn(&s, meridian, (lo, hi)) else {
            continue;
        };
        let on = support_side(body, link.convexity, f)?;
        let mut bound = g.scaled(sided(on, T::one()));
        let (foot, other) = (sheet(foot), sheet(other));
        let outer = on == geom_brep::SurfaceSide::Outer;
        if outer && matches!(bound, SheetFn::Circle { .. }) {
            chords.push((foot, other));
        }
        // Whether a face on the support's surface lies on the bound's zero
        // set, so that it is not metered.
        let mut on_zero = true;
        let past = ball.is_none() && certified_hi(bound.at(other.0, other.1)) >= 0.0;
        match bound {
            // Side of a circle the band leaves behind the edge.
            SheetFn::Circle { p, q, r, .. } if past && !outer => {
                // The circle's tangent at the edge, toward the foot.
                let (dr, dz) = (q - ps.1, ps.0 - p);
                let ahead = sign(dr * (foot.0 - ps.0) + dz * (foot.1 - ps.1));
                bound = if certified_lo(ahead.abs()) > 0.0 {
                    Ahead::Circle { p, q, r }.or_behind(ps, (dr * ahead, dz * ahead))
                } else {
                    bound.scaled(T::zero())
                };
                on_zero = false;
            }
            // Side of a cone: of the edge's own nappe, whose trace is a
            // line. The other nappe is no part of the support, and where
            // the band is outside the cone it may stand in the band.
            SheetFn::Cone { q, cos, sin, .. } => {
                let nappe = sign(ps.1 - q);
                bound = SheetFn::Line {
                    alpha: cos,
                    beta: -sin * nappe,
                    gamma: q * sin * nappe,
                }
                .scaled(sided(on, nappe.abs()));
                let level = sheet(center).1;
                on_zero = !outer || certified_lo((level - q) * nappe - reach) > 0.0;
            }
            _ => {}
        }
        if on_zero {
            sides.push(surface_key(body, f)?);
        }
        bounds.push((Role::Side(f), in_sheet(bound, slack)));
    }
    match ball {
        // A torus band: its spine circle through the ball's centre `c`, of
        // the ball's radius.
        Some((c, minor_radius)) => {
            let major_radius = big;
            // The sector, on P's side.
            let pc = sheet(c);
            for f in [st.fa, st.fb] {
                let pf = sheet(f);
                let u = (pf.0 - pc.0, pf.1 - pc.1);
                let v = (ps.0 - pc.0, ps.1 - pc.1);
                let k = (v.0 * u.0 + v.1 * u.1) / (u.0.powi(2) + u.1.powi(2));
                let w = (v.0 - u.0 * k, v.1 - u.1 * k);
                let len = (w.0.powi(2) + w.1.powi(2)).sqrt();
                let (alpha, beta) = (-w.0 / len, -w.1 / len);
                let line = SheetFn::Line {
                    alpha,
                    beta,
                    gamma: -(alpha * pc.0 + beta * pc.1),
                };
                bounds.push((Role::Other, in_sheet(line, T::zero())));
            }
            // Outside the ball, inside the disk through P.
            let zc = sheet(center).1;
            for (role, r, sigma) in [
                (Role::Band, minor_radius, -T::one()),
                (Role::Disk, reach, T::one()),
            ] {
                let circle = SheetFn::Circle {
                    p: major_radius,
                    q: zc,
                    r,
                    sigma,
                };
                bounds.push((role, in_sheet(circle, T::zero())));
            }
        }
        // A chamfer's cross-section lies between the supports above and the
        // generator, on P's side of it. A support that curves away from
        // the band (its ball side outside a circle) bulges into the
        // triangle of the rim and the two feet and turns off past its
        // foot, so ahead of the edge the chord from the rim to the foot
        // bounds the cross-section too.
        None => {
            let (pa, pb) = (sheet(st.fa), sheet(st.fb));
            // The line through `p` and `q`, negative on the side of `on`.
            let half = |p: (T, T), q: (T, T), on: (T, T)| {
                let (dr, dz) = (q.0 - p.0, q.1 - p.1);
                let len = (dr.powi(2) + dz.powi(2)).sqrt();
                let (alpha, beta) = (-dz / len, dr / len);
                let gamma = (dz * p.0 - dr * p.1) / len;
                let w = -sign(alpha * on.0 + beta * on.1 + gamma);
                (alpha * w, beta * w, gamma * w)
            };
            let (alpha, beta, gamma) = half(pa, pb, ps);
            let strip = SheetFn::Line { alpha, beta, gamma };
            bounds.push((Role::Band, in_sheet(strip, T::zero())));
            for (foot, other) in chords {
                let (alpha, beta, gamma) = half(ps, foot, other);
                let toward = (foot.0 - ps.0, foot.1 - ps.1);
                let cut = Ahead::Line { alpha, beta, gamma }.or_behind(ps, toward);
                bounds.push((Role::Other, in_sheet(cut, T::zero())));
            }
        }
    }
    // A windowed arc is taken over its own window: one wedge per piece of
    // it, each the half-spaces through the axis behind the piece's start
    // and ahead of its end, on the side of its middle, which hold the
    // band's material and its strips there. An arc whose pieces do not
    // read certainly under a half turn keeps the whole circle.
    let mut wedges: Vec<(Vec<Bound<T>>, Vec<FaceKey>)> = Vec::new();
    if arc.windowed {
        let (c, t0, t1) = carrier_of(body, link.edge())?;
        let (from, to) = body
            .edge_vertices(link.edge())
            .ok_or_else(|| unresolved(EntityId::Edge(link.edge()), "a circular link's edge"))?;
        if let Some(pieces) = super::surgery::arc_wedges(&c, (t0, t1)) {
            let last = pieces.len().saturating_sub(1);
            for (k, piece) in pieces.into_iter().enumerate() {
                let mut wedge = Vec::with_capacity(4);
                let mut caps = Vec::new();
                let ends = [(k == 0).then_some(from), (k == last).then_some(to)];
                for ((o, into), end) in piece.sides.into_iter().zip(ends) {
                    let cap = match end {
                        Some(v) => arc_cap(body, link, arc, v, piece.mid)?,
                        None => None,
                    };
                    // Where it meets other bands it ends at its own end, and
                    // what they take past that is [`turn_reach`]'s or the
                    // corner patch's.
                    if cap.is_none() || end.is_some_and(|v| arc.corners.contains(&v)) {
                        wedge.push(half_space(o, into, piece.mid));
                    }
                    if let Some((face, bound)) = cap {
                        caps.push(face);
                        wedge.extend(bound);
                    }
                }
                wedges.push((wedge, caps));
            }
        }
    }
    if wedges.is_empty() {
        wedges.push((Vec::new(), Vec::new()));
    }
    let mut stretches = Vec::with_capacity(wedges.len());
    for (wedge, caps) in wedges {
        let mut bounds = bounds.clone();
        bounds.extend(wedge.iter().map(|b| (Role::Other, b.clone())));
        // Per support, the disk of the chord about the rim in the meridian
        // sheet: a closed rim bounds its planar support, so the face lies on
        // one side of the rim alone; within the wedge, where there is one.
        let mut replaces = Vec::new();
        for (f, foot) in [(link.face_a, st.fa), (link.face_b, st.fb)] {
            let chord = (foot - st.p).norm();
            let ring = in_sheet(
                SheetFn::Circle {
                    p: ps.0,
                    q: ps.1,
                    r: chord,
                    sigma: T::one(),
                },
                T::zero(),
            );
            let gap = |p: Point3<T>| ring.at(p) + chord;
            // The disk has no one-sided form to narrow to: `screened`
            // refuses a vertex in it, and its vacancy changes nothing here.
            let mut region = vec![ring.clone()];
            region.extend(wedge.iter().cloned());
            let _vacant = screened(body, (request, &[]), f, &region, None, gap, band)?;
            replaces.push((f, region));
        }
        // Over line traces (a plane, a cylinder) a whole closed rim's
        // bounds are its band's own cross-section revolved, and
        // `at_strict` takes the slack the other way; over a cone's, a
        // sphere's or a torus's they are read as bounds alone.
        stretches.push(Stretch {
            core: if exact {
                bounds.iter().map(|(_, b)| b.clone()).collect()
            } else {
                Vec::new()
            },
            bounds,
            lo,
            hi,
            chain,
            sheet: Some(meridian),
            sides: sides.clone(),
            surface: link.blend.surface.clone(),
            replaces,
            confine: None,
            chains: vec![chain],
            skip: caps,
            width: reach,
            spine: None,
            strips: Vec::new(),
        });
    }
    Ok(stretches)
}

/// **Whether a turn's corner certainly points out**: each of its edges
/// leaves the vertex on the face's own side of the other's wall, under it
/// where the bands take and over it where they fill.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn points_out<T: Decide + Bounds>(
    body: &Body<T>,
    turn: &Turn<T>,
    convexity: Convexity,
) -> Result<bool, BlendError> {
    let pv = point_of(body, turn.vertex)?;
    let [a, b] = turn.meet.trihedron.others;
    let mut out = true;
    for (d, wall) in turn.meet.out.into_iter().zip([b, a]) {
        let ahead = d.dot(normal_at(body, wall, pv)?);
        out &= certified_lo(match convexity {
            Convexity::Convex => -ahead,
            Convexity::Concave => ahead,
        }) > 0.0;
    }
    Ok(out)
}

/// **A wall of a corner beside a round rim, where it bounds the other edge's
/// band**: near the vertex of a corner that points out.
struct WallNear<T: Real> {
    at: (VertexKey, FaceKey),
    bound: Bound<T>,
}

/// The two walls of `turn`, a corner that points out ([`points_out`]) with a
/// round rim, each as it bounds the other edge's band.
///
/// **How near.** Within the least of the two edges' far ends and of the point
/// where their carriers cross again, each edge runs from the vertex out of
/// the ball and neither carrier meets the other but at the vertex. So what
/// lies over one edge there and is joined to it is on the face's side of the
/// other's carrier. Farther off a carrier says nothing.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn walls_near<T: Decide + Bounds>(
    body: &Body<T>,
    turn: &Turn<T>,
    links: [&Link<T>; 2],
) -> Result<Vec<WallNear<T>>, BlendError> {
    let Some(seam) = turn.meet.seam else {
        return Ok(Vec::new());
    };
    let pv = point_of(body, turn.vertex)?;
    let mut r = (point_of(body, links[0].far_end(turn.vertex))? - pv)
        .norm()
        .min((point_of(body, links[1].far_end(turn.vertex))? - pv).norm());
    if let Some(again) = seam.crosses_again() {
        r = r.min((again - pv).norm());
    }
    let mut walls = Vec::with_capacity(2);
    for wall in turn.meet.trihedron.others {
        let surface = surface_of(body, wall)?;
        // A point on the face's side: a quarter of the way in, which on a
        // round wall is short of its axis, `r` being a chord of it at most.
        let n = normal_at(body, wall, pv)?.normalize() * (r / T::from_f64(4.0));
        let inside = match links[0].convexity {
            Convexity::Convex => pv - n,
            Convexity::Concave => pv + n,
        };
        let Some(off) = surface_distance(&surface, inside) else {
            continue;
        };
        let bound = Bound::SideNear {
            s: surface,
            w: -sign(off),
            o: pv,
            r,
        };
        walls.push(WallNear {
            at: (turn.vertex, wall),
            bound,
        });
    }
    Ok(walls)
}

/// **What two bands take beside the vertex of a turn past both their ends**:
/// the one region that, with each band's reach over its own edge, holds all
/// that goes there. It lies past the end of either edge, under the shared
/// face, short of both bands' trims and outside both bands, no farther from
/// the vertex than their seam goes. A corner that points out has none
/// ([`points_out`]): the solid beside its vertex stands over one edge or the
/// other.
///
/// **Nothing else goes.** Seen from the shared face at one depth, each band
/// has moved its side of the face in, and a point goes where it lies short of
/// either side so moved, up to where the two cross. Each link's own reach
/// holds the points that stand over its own edge. One that stands over
/// neither edge lies past both ends, which only a corner that points in has:
/// there it goes where it lies short of both, so it is in this region but for
/// its distance. And on the curve that lies one offset off a side, the
/// distance from the vertex grows from that side's end all the way to the
/// seam, so none is farther than the seam goes
/// ([`Seam::past`](super::seam::Seam::past)); between two planes the seam is
/// the mitre, and lies in the triangle of the vertex and its two ends.
///
/// This takes the two walls to lean alike off the shared face. Where they do
/// not, solid can stand over one edge's run, outside that edge's wall and past
/// the other's end, in neither band's reach nor in this region. No such
/// corner that points in is built today: the battery refuses its feet or its
/// lean before the reach is read. Whoever lifts that has to state this third
/// place.
///
/// **It is the same for bands that fill**, with air for solid: a corner of the
/// shared face that points in for them is a boss's own that points out, and
/// what the two add past both its walls lies past both ends, in this region.
///
/// **And all of it goes**, where it is solid: a point short of both sides is
/// short of the one on whose side of the seam it lies. No bound is a wall's
/// carrier: a wall ends where its edge does, and its carrier runs on, past
/// the vertex and past its own far end, with the solid on either side.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn turn_reach<T: Decide + Bounds>(
    body: &Body<T>,
    turn: &Turn<T>,
    [(ca, a), (cb, b)]: [(usize, &Link<T>); 2],
) -> Result<Vec<Stretch<T>>, BlendError> {
    let (shared, others) = (turn.meet.trihedron.shared, turn.meet.trihedron.others);
    let pv = point_of(body, turn.vertex)?;
    let shared_surface = surface_of(body, shared)?;
    // Short of both trims: past its trim, a band's surface comes round on the
    // material's other side.
    let mut short = Vec::new();
    let radius = match turn.meet.seam {
        Some(seam) => {
            let down = UnitVec3::along(seam.down);
            for rim in seam.rims {
                short.push(match rim {
                    SeamRim::Line { origin, out, .. } => half_space(origin, out, pv),
                    SeamRim::Circle {
                        center,
                        radius,
                        out,
                    } => Bound::Tube {
                        axis: geom::Line {
                            origin: center,
                            dir: down,
                        },
                        r: radius,
                        inside: certified_hi(out) < 0.0,
                    },
                });
            }
            // No deeper than the bands go: under them a ball's surface comes
            // round again.
            short.push(half_space(turn.foot, seam.down, pv));
            let deep = seam.ends[0].depth.max(seam.ends[1].depth);
            (seam.past().powi(2) + deep.powi(2)).sqrt()
        }
        None => {
            for l in [a, b] {
                let st = station(l, pv)?;
                if let Some((c, _)) = st.c {
                    for f in [st.fa, st.fb] {
                        let w = geom::Line::chord(c, f).0.offset(pv);
                        short.push(half_space(c, w, pv));
                    }
                }
            }
            let mut ends = vec![turn.meet.crossing, turn.foot];
            ends.extend(turn.overrun().map(|o| o.end));
            let far = ends.into_iter().map(|p| (p - pv).norm());
            far.fold(T::zero(), T::max)
        }
    };
    let mut kept = vec![(Role::Other, Bound::InsideBall { o: pv, r: radius })];
    kept.extend(short.into_iter().map(|b| (Role::Other, b)));
    kept.extend(turn.meet.out.map(|n| {
        let n = n.normalize();
        let d = (pv - Point3::origin()).dot(n);
        (Role::Other, Bound::Affine { n, d })
    }));
    for l in [a, b] {
        kept.extend(side_of_point(&l.blend.surface, pv).map(|b| (Role::Band, b)));
    }
    let mut chains = vec![ca, cb];
    chains.sort_unstable();
    chains.dedup();
    let e = Vec3::new(radius, radius, radius);
    let mut skip = vec![shared, others[0], others[1]];
    skip.sort_unstable();
    let mut bounds = kept.clone();
    bounds.extend(side_of_point(&shared_surface, turn.foot).map(|b| (Role::Side(shared), b)));
    let kept: Vec<Bound<T>> = kept.into_iter().map(|(_, b)| b).collect();
    Ok([(ca, a), (cb, b)]
        .into_iter()
        .map(|(chain, l)| Stretch {
            bounds: bounds.clone(),
            core: Vec::new(),
            lo: pv - e,
            hi: pv + e,
            chain,
            sheet: None,
            sides: Vec::new(),
            surface: l.blend.surface.clone(),
            replaces: [shared, others[0], others[1]]
                .into_iter()
                .map(|f| (f, kept.clone()))
                .collect(),
            confine: None,
            chains: chains.clone(),
            skip: skip.clone(),
            width: radius,
            spine: None,
            strips: Vec::new(),
        })
        .collect())
}

/// **An axis's canonical frame**: the same line through the point of it
/// nearest the origin, with its unit direction signed so that its
/// largest component is positive. Coaxial bands share it, so the bounds of one are functions
/// of the other's sheet too ([`Stretch::sheet`]); a frame that differs in
/// a bit only loses that sharing.
// sole-bounds: selection — picks the sign of a band's axis (its largest component positive) and the
// axis point nearest the origin, so coaxial bands share one sheet frame. Either sign is a valid
// frame, the construction is the same on both, and nothing decided reads which was taken
fn canonical_axis<T: Bounds>(axis: geom::Line<T>) -> geom::Line<T> {
    let geom::Line { origin: p, dir: a } = axis;
    let k = [a.get().x, a.get().y, a.get().z]
        .into_iter()
        .max_by(|x, y| certified_lo(*x).abs().total_cmp(&certified_lo(*y).abs()))
        .unwrap_or(a.get().x);
    let a = if certified_lo(k) < 0.0 { -a } else { a };
    let v = p - Point3::origin();
    geom::Line {
        origin: p - a.get() * v.dot(a.get()),
        dir: a,
    }
}

/// **A mixed turn's near band, cut off in the far band's strip
/// plane** (the odd edge with one pair edge: the pair strip ends in the
/// odd strip's plane, `band_end::Turn`), where a uniform turn's ends in
/// its third face's.
struct MixedCut<T: Real> {
    vertex: VertexKey,
    near: EdgeKey,
    origin: Point3<T>,
    normal: Vec3<T>,
}

/// The verdict's mixed turns ([`MixedCut`]): those whose two links
/// differ in convexity, each the overrun the battery decided.
fn mixed_cuts<T: Real>(
    turns: &[Turn<T>],
    all: &[(usize, &Link<T>)],
) -> Result<Vec<MixedCut<T>>, BlendError> {
    let mut cuts = Vec::new();
    for t in turns {
        let link = |e: EdgeKey| {
            all.iter()
                .map(|(_, l)| *l)
                .find(|l| l.edge() == e)
                .ok_or_else(|| {
                    disagrees(
                        EntityId::Vertex(t.vertex),
                        "a turn's requested edge is not a link of the request",
                    )
                })
        };
        let pair = [
            link(t.meet.trihedron.edges[0])?,
            link(t.meet.trihedron.edges[1])?,
        ];
        if pair[0].convexity == pair[1].convexity {
            continue;
        }
        let TurnRunOut::Overrun(o) = &t.run_out else {
            return Err(disagrees(
                EntityId::Vertex(t.vertex),
                "a mixed turn whose feet on its third edge meet",
            ));
        };
        // The far strip's plane, through its two trimlines.
        let far = &pair[o.far].blend;
        let (Some(a), Some(b)) = (far.trim_a.0.as_line(), far.trim_b.0.as_line()) else {
            return Err(disagrees(
                EntityId::Vertex(t.vertex),
                "a mixed turn's far band is not a chamfer strip",
            ));
        };
        cuts.push(MixedCut {
            vertex: t.vertex,
            near: pair[o.near()].edge(),
            origin: a.origin,
            normal: a.dir.get().cross(b.origin - a.origin),
        });
    }
    Ok(cuts)
}

/// **Where one link's window ends at a corner patch**: the points
/// whose run along the link's edge its window spans there (`window`),
/// and those past whose stations, away from the vertex, its prism is
/// its band's material exactly (`core`).
struct PatchEnd<T: Real> {
    edge: EdgeKey,
    window: Vec<Point3<T>>,
    core: Vec<Point3<T>>,
}

/// A corner patch's reach, and where each incident link's window ends.
type CornerReach<T> = (Stretch<T>, Vec<PatchEnd<T>>);

/// **The reach of a corner patch** at `v` (module docs), and where each
/// incident link's window ends there: at a uniform corner, over the
/// run of the ball's centre (the chamfer's vertex and three feet) along
/// its edge, its core from the vertex; at a mixed corner, as
/// [`mixed_corner_reach`] says. `None` where the corner is neither three
/// plane supports with three requested links nor a corner with a round
/// rim (`rounds`).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn corner_reach<T: Decide + Bounds>(
    body: &Body<T>,
    v: VertexKey,
    here: &[(usize, &Link<T>)],
    (mixed, rounds): (&[MixedVertex], &[RoundCorner<T>]),
    (ball, kind): (Size<T>, BlendKind),
    band: Band,
) -> Result<Option<CornerReach<T>>, BlendError> {
    let size = ball.get();
    let links: Vec<&Link<T>> = here.iter().map(|(_, l)| *l).collect();
    let mut chains: Vec<usize> = here.iter().map(|(ci, _)| *ci).collect();
    chains.sort_unstable();
    chains.dedup();
    let chain = chains.first().copied().unwrap_or(0);
    let pv = point_of(body, v)?;
    let faces = faces_at(body, v)?;
    if faces.len() != 3 || links.len() != 3 {
        return Ok(None);
    }
    let round = rounds.iter().find(|c| c.vertex == v);
    let mut surfaces = Vec::new();
    for f in &faces {
        let s = surface_of(body, *f)?;
        if round.is_none() && !matches!(s, Surface::Plane { .. }) {
            return Ok(None);
        }
        surfaces.push(s);
    }
    let normals = [
        normal_at(body, faces[0], pv)?,
        normal_at(body, faces[1], pv)?,
        normal_at(body, faces[2], pv)?,
    ];
    if links.iter().any(|l| l.convexity != links[0].convexity) {
        let m = mixed.iter().find(|m| m.vertex == v).ok_or_else(|| {
            disagrees(
                EntityId::Vertex(v),
                "a corner whose convexity mixes is not a mixed corner the battery admitted",
            )
        })?;
        return mixed_corner_reach(
            body,
            *m,
            here,
            (&faces, pv, normals),
            (ball, kind, band),
            chains,
        )
        .map(Some);
    }
    let mut bounds = Vec::new();
    let mut confine = None;
    let (anchors, surface) = match kind {
        BlendKind::Fillet => {
            // The centre, and the sphere's frame: about any axis at a round
            // corner, since the reach reads the sphere, not its chart.
            let (c, frame) = match round {
                Some(round) => (
                    round.centre,
                    Frame::of_motion(&RigidMotion::axes_xy(round.centre)),
                ),
                None => {
                    let ball = corner_ball([pv; 3], normals, ball, links[0].convexity, band)
                        .map_err(corner_missed(v))?;
                    (ball.center, ball.frame)
                }
            };
            bounds.push((Role::Band, Bound::OutsideBall { o: c, r: size }));
            // The corner's material lies within the centre's distance from
            // the vertex, and on the vertex's side of the plane through the
            // centre normal to it (module docs).
            bounds.push((
                Role::Other,
                Bound::InsideBall {
                    o: c,
                    r: (pv - c).norm(),
                },
            ));
            // Each bound here is a half space whose plane goes through the
            // centre. What the patch takes is what the centre sees through
            // the ball's triangle, up to the walls: each band ends in the
            // plane of two of the three feet and the centre, so every ray to
            // it is a sum of the three to the feet, with no share less than
            // nothing. So a half space that holds the three feet holds all of
            // it. At a round corner a wall may curve its foot out of one, and
            // it is stated only where they read inside. The feet on the faces
            // of `ends`, a link's two supports, are on the plane that its
            // band ends in, and are not read; the vertex is read too.
            let states = |b: &Bound<T>, ends: [Option<FaceKey>; 2]| {
                round.is_none_or(|r| {
                    let feet = [(r.shared, r.foot), r.walls[0], r.walls[1]];
                    certified_hi(b.at(pv)) <= 0.0
                        && feet
                            .into_iter()
                            .filter(|(f, _)| !ends.contains(&Some(*f)))
                            .all(|(_, p)| certified_hi(b.at(p)) <= 0.0)
                })
            };
            let ball_side = half_space(c, c - pv, pv);
            if states(&ball_side, [None; 2]) {
                bounds.push((Role::Other, ball_side));
            }
            // Each band ends in the plane through the centre normal to its
            // edge, and where the centre lies ahead of the vertex along
            // that edge the patch lies on the vertex's side of it. Where
            // it lies behind (an oblique corner), the band runs past the
            // vertex and the plane bounds nothing here.
            for l in &links {
                let on = [Some(l.face_a), Some(l.face_b)];
                // A circular rim's direction there is square to the
                // meridian its band ends in, which holds its axis and the
                // centre.
                if l.arm.is_coaxial() {
                    if let Some(axis) = l.blend.surface.axis_line() {
                        let square = axis.dir.get().cross(axis.offset(c));
                        let end = half_space(c, square, pv);
                        if states(&end, on) {
                            bounds.push((Role::Other, end));
                        }
                    }
                    continue;
                }
                let far = l.far_end(v);
                let tau = point_of(body, far)? - pv;
                // A sign read alone: `tau` is the edge's chord, not unit,
                // so the offset is not metres, and only its sign (which
                // scaling `tau` keeps) is read.
                if certified_lo(geom::plane_offset(pv, tau, c)) > 0.0 {
                    let end = half_space(c, tau, pv);
                    if states(&end, on) {
                        bounds.push((Role::Other, end));
                    }
                }
            }
            let sphere = Surface::Sphere {
                frame,
                radius: super::arms::ball_radius(ball, EntityId::Vertex(v), band)?,
            };
            (vec![c], sphere)
        }
        BlendKind::Chamfer => {
            // Each support's foot: where the two trimlines on it cross.
            let mut feet = Vec::new();
            for (f, n) in faces.iter().zip(normals) {
                let trims: Vec<&Curve3<T>> = links
                    .iter()
                    .filter_map(|l| l.trim_on(*f).map(|t| &t.0))
                    .collect();
                let [Curve3::Line(a), Curve3::Line(b)] = trims[..] else {
                    return Ok(None);
                };
                feet.push(line_meet(*a, *b, n));
            }
            let feet = [feet[0], feet[1], feet[2]];
            let patch =
                chamfer_corner_patch(feet, normals[0] + normals[1] + normals[2], band).map_err(
                    carrier_frame_refused(BlendSite::Joint { vertex: v }, EntityId::Vertex(v)),
                )?;
            let Surface::Plane {
                frame: carrier_frame,
                ..
            } = patch
            else {
                return Ok(None);
            };
            let (origin, normal) = (carrier_frame.origin(), carrier_frame.axis());
            bounds.push((Role::Band, half_space(origin, normal, pv)));
            // The patch is the triangle of the feet: each strip meets it
            // along the segment between the two feet on its supports.
            let mid = centroid(&feet);
            confine = Some(
                links
                    .iter()
                    .filter_map(|l| match l.blend.surface {
                        Surface::Plane { frame, .. } => {
                            let (origin, normal) = (frame.origin(), frame.axis());
                            Some(half_space(origin, normal, mid))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>(),
            );
            (vec![pv, feet[0], feet[1], feet[2]], patch)
        }
    };
    for (f, s) in faces.iter().zip(&surfaces) {
        let on = support_side(body, links[0].convexity, *f)?;
        bounds.extend(side(s, on).map(|b| (Role::Side(*f), b)));
    }
    let kept: Vec<Bound<T>> = bounds
        .iter()
        .filter(|(role, _)| !matches!(role, Role::Side(_)))
        .map(|(_, b)| b.clone())
        .collect();
    let far = farthest(pv, &anchors);
    let far = far + far;
    let e = Vec3::new(far, far, far);
    let ends = links
        .iter()
        .map(|l| PatchEnd {
            edge: l.edge(),
            window: anchors.clone(),
            core: vec![pv],
        })
        .collect();
    Ok(Some((
        Stretch {
            bounds,
            core: Vec::new(),
            lo: pv - e,
            hi: pv + e,
            chain,
            sheet: None,
            sides: faces
                .iter()
                .map(|f| surface_key(body, *f))
                .collect::<Result<_, _>>()?,
            replaces: faces.iter().map(|f| (*f, kept.clone())).collect(),
            confine,
            chains,
            surface,
            skip: {
                let mut at_v = faces.clone();
                at_v.sort_unstable();
                at_v
            },
            width: far,
            spine: None,
            strips: Vec::new(),
        },
        ends,
    )))
}

/// **The reach of a mixed corner's patch** at `m.vertex`: the link the
/// pair runs on through, resting on `E` and on the odd band, from its
/// geometry as the plan derives it ([`mixed_corner_geometry`]). The
/// region changes material on both sides of the reflex dihedral, so no
/// support but `E` bounds it.
///
/// - **Fillet**: the torus's piece between `E` and the odd band, over
///   the turn between the pair's two rests: on the torus centre's side
///   of `E` and on `E`'s side of the plane through the centre parallel
///   to it, between the odd band's radius and twice it about the odd
///   band's axis, outside the torus's tube, and within the wedge through
///   that axis and the two rests. In the meridian sheet that is the
///   section the torus leaves between `E` and the odd band's cylinder,
///   which holds the material the link changes. It also holds what the
///   odd band would fill and the torus cuts back (air at a flush corner,
///   the boss at an inset one), which the result leaves as it was: a
///   superset, so a feature there refuses as a bound. Each pair band
///   ends at its rest's plane, square to its edge; the odd band ends in
///   `E` and is its own material from the centre's plane on.
/// - **Chamfer**: the mitred strip's prism: on the patch's side of `E`,
///   of the odd strip's plane and of the patch's plane, between the two
///   mitres, each the plane through a pair band's three section points
///   (the trimline crossing on the odd edge's face, its host foot on
///   `E`, and between them their common point on the pair edge's line).
///   It is the convex hull of those six points, and holds the strip's
///   cut-back fill as the fillet's region does. Each pair band runs to
///   its mitre, from the nearer of its host foot's and its crossing's
///   stations, and is its own material from the farther; the odd band
///   ends in `E` and is its own material from the crossings' station.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn mixed_corner_reach<T: Decide + Bounds>(
    body: &Body<T>,
    m: MixedVertex,
    here: &[(usize, &Link<T>)],
    (faces, pv, normals): (&[FaceKey], Point3<T>, [Vec3<T>; 3]),
    (ball, kind, band): (Size<T>, BlendKind, Band),
    chains: Vec<usize>,
) -> Result<CornerReach<T>, BlendError> {
    let v = m.vertex;
    let links: Vec<&Link<T>> = here.iter().map(|(_, l)| *l).collect();
    let MixedGeometry {
        arcs,
        surface,
        host_normal: n_e,
        pair,
        ..
    } = mixed_corner_geometry((v, m), &links, faces, (pv, normals), (ball, kind), band)?;
    // The patch is the pair's link, and does to the material what the
    // pair's bands do: the reach is named by a pair band's chain.
    let chain = here
        .iter()
        .find(|(_, l)| l.edge() == pair[0].edge)
        .map_or(0, |(ci, _)| *ci);
    let mut bounds = Vec::new();
    let mut ends = Vec::new();
    let (lo, hi, width) = match kind {
        BlendKind::Fillet => {
            let MixedLink { rests, odd, major } = arcs.mixed_link().ok_or_else(|| {
                disagrees(
                    EntityId::Vertex(v),
                    "a mixed corner's fillet patch has no link",
                )
            })?;
            let (q, axis, radius) = (odd.centre, odd.normal, odd.radius);
            let p_e = q + n_e * (pv - q).dot(n_e);
            let spine = geom::Line {
                origin: q,
                // The section plane's unit normal ([`BallSection`]).
                dir: axis,
            };
            bounds.push((Role::Side(m.pair.shared), half_space(pv, n_e, q)));
            bounds.push((Role::Other, half_space(q, n_e, p_e)));
            for (r, inside) in [(radius, false), (major, true)] {
                bounds.push((
                    Role::Other,
                    Bound::Tube {
                        axis: spine,
                        r,
                        inside,
                    },
                ));
            }
            for (i, (_, c)) in rests.iter().enumerate() {
                let (_, beyond) = rests[1 - i];
                bounds.push((Role::Other, half_space(q, axis.get().cross(*c - q), beyond)));
            }
            let meridian = canonical_axis(spine);
            bounds.push((
                Role::Band,
                Bound::Sheet {
                    axis: meridian,
                    f: SheetFn::Circle {
                        p: major,
                        q: sheet_of(meridian, q).1,
                        r: radius,
                        sigma: -T::one(),
                    },
                    slack: T::zero(),
                },
            ));
            ends.push(PatchEnd {
                edge: m.pair.third,
                window: vec![p_e, q],
                core: vec![q],
            });
            for (edge, c) in rests {
                ends.push(PatchEnd {
                    edge,
                    window: vec![c],
                    core: vec![c],
                });
            }
            // The region lies in the torus's convex hull, `ρ ≤ R + r`
            // about its axis and within `r` of its centre along it: its
            // box is that of the torus's cover.
            let frame = surface.frame().ok_or_else(|| {
                disagrees(
                    EntityId::Vertex(v),
                    "a mixed corner's fillet patch is not a torus",
                )
            })?;
            let (lo, hi) = Cover::torus(&frame, major, radius)
                .map(|c| c.box_in(&BoxAxes::World))
                .ok_or_else(|| {
                    disagrees(EntityId::Vertex(v), "a mixed corner's torus is not finite")
                })?;
            (lo, hi, radius)
        }
        BlendKind::Chamfer => {
            // Per pair band: its crossing on the odd edge's face, its
            // host foot on `E`, and the crossing's foot on `E`, which
            // lies on the pair edge's line.
            let mitres = pair.map(|f| (f, f.wall - n_e * (f.wall - pv).dot(n_e)));
            let points: Vec<Point3<T>> = mitres
                .iter()
                .flat_map(|(f, c)| [*c, f.wall, f.host])
                .collect();
            let inside = centroid(&points);
            let [(f, c), (g, _)] = mitres;
            // The odd strip's plane holds both crossings and their feet on
            // `E`; the patch's both crossings and the host feet.
            let across = g.wall - f.wall;
            bounds.push((Role::Side(m.pair.shared), half_space(pv, n_e, inside)));
            bounds.push((
                Role::Other,
                half_space(f.wall, across.cross(c - f.wall), inside),
            ));
            bounds.push((
                Role::Band,
                half_space(f.wall, across.cross(f.host - f.wall), inside),
            ));
            for (f, c) in &mitres {
                bounds.push((
                    Role::Other,
                    half_space(*c, (f.wall - *c).cross(f.host - *c), inside),
                ));
            }
            ends.push(PatchEnd {
                edge: m.pair.third,
                window: vec![pv, f.wall, g.wall],
                core: vec![f.wall, g.wall],
            });
            for (f, _) in &mitres {
                ends.push(PatchEnd {
                    edge: f.edge,
                    window: vec![f.host, f.wall],
                    core: vec![f.host, f.wall],
                });
            }
            // The region is the hull of its two mitres' triangles.
            let (lo, hi) = Cover::points(points.clone())
                .map(|c| c.box_in(&BoxAxes::World))
                .ok_or_else(|| {
                    disagrees(
                        EntityId::Vertex(v),
                        "a mixed corner's mitres are not finite",
                    )
                })?;
            (lo, hi, farthest(pv, &points))
        }
    };
    // Each support is replaced where it lies in the region: its own
    // side, which a face on it touches everywhere, read out.
    let replaces = faces
        .iter()
        .map(|f| {
            let kept = bounds
                .iter()
                .filter(|(role, _)| *role != Role::Side(*f))
                .map(|(_, b)| b.clone())
                .collect();
            (*f, kept)
        })
        .collect();
    let mut skip = faces.to_vec();
    skip.sort_unstable();
    Ok((
        Stretch {
            bounds,
            core: Vec::new(),
            lo,
            hi,
            chain,
            sheet: None,
            sides: vec![surface_key(body, m.pair.shared)?],
            surface,
            replaces,
            confine: None,
            chains,
            skip,
            width,
            spine: None,
            strips: Vec::new(),
        },
        ends,
    ))
}

/// `n·τ` where the plane normal to `n` certainly crosses the line along
/// `τ`, its bracket clear of zero; `None` where it may run along it.
// sole-bounds: selection — `n·τ` is kept only where its bracket's magnitude clears zero, so the
// plane certainly crosses the line; `None` otherwise. The classification is the value channel's at
// a dual, and the answer it selects is constant on the open set where the product is nonzero; the
// product itself is returned in the scalar
fn crossing<T: Bounds>(n: Vec3<T>, tau: Vec3<T>) -> Option<T> {
    let along = n.dot(tau);
    (certified_lo(along.abs()) > 0.0).then_some(along)
}

/// How far the farthest of `pts` stands from `o`.
fn farthest<T: Real>(o: Point3<T>, pts: &[Point3<T>]) -> T {
    pts.iter().fold(T::zero(), |m, x| m.max((*x - o).norm()))
}

/// **A clearance as a walk leaves it**: a lower bound, and the cap that
/// ran out where more cells may still have raised it.
struct Cleared<'a, T> {
    bound: T,
    open: Open<'a>,
}

/// **The least cell bound of a face against a reach, over the cells of
/// `root`**: `read` gives each cell the reach's bound (`inner`) and what
/// clears it, the greater of that and the bound of the face's own surface.
/// A cell not clear is halved until it is, it is too fine to halve
/// (`site`), or the `cells` are spent.
// sole-bounds: selection — the blend reach meter's cell driver. The read decides whether a cell is
// clear, which selects whether it is halved and which of two lower bounds it gives the face: the
// larger, when the face's own surface or a bound of the reach clears the cell, and the reach's
// bound alone otherwise, which is the smaller. Every contribution is a lower bound of the face's
// clearance over the face points the cell can hold, so the selection moves tightness and cost,
// never what the least bound encloses, and the funnel decides that least bound
fn clearance<'a, T: Bounds, P: 'a>(
    root: P,
    site: TestSite,
    middle: fn(&P) -> P,
    read: impl Fn(&P) -> Reading<T, P> + 'a,
    cells: Allowed,
    band: Band,
) -> Cleared<'a, T> {
    // Breadth first, so that when the budget runs out every cell left is
    // as small as the ones already read.
    let mut queue = VecDeque::from([root]);
    let mut least: Option<T> = None;
    let mut work = Counter::new(cells);
    // The cells left uncleared with the budget spent, and whether one too
    // fine to halve was.
    let (mut left, mut floor) = (Vec::new(), false);
    let search = geom_core::work::Search::open();
    while let Some(cell) = queue.pop_front() {
        search.round();
        let reading = read(&cell);
        let small = fine(site, reading.width, band);
        let given = if sure(CELL_CLEAR, reading.clear, band) {
            reading.clear
        } else {
            if work.admits(1) {
                work.spend(1);
            }
            if !small && work.admits(1) {
                queue.extend(reading.halves);
                continue;
            }
            if small {
                floor = true;
            } else {
                left.push(cell);
            }
            // A cell neither bound clears may hold a point of the face, so
            // what it gives the face is the reach's bound alone.
            reading.inner
        };
        least = Some(least.map_or(given, |l| l.min(given)));
    }
    Cleared {
        bound: least.unwrap_or_else(|| band.escalate_width().at::<T>()),
        open: Box::new(move || {
            let settled = floor || left.is_empty() || leads_to_floor(left, &middle, &read, band);
            Stop::out_of(&work, settled).ran_out()
        }),
    }
}

/// An axis-aligned box, by its two corners.
type Corners = ([f64; 3], [f64; 3]);

/// The one point in the middle of a box, as a box.
fn box_middle(&(lo, hi): &Corners) -> Corners {
    let mid = core::array::from_fn(|k| geom::mid_param(lo[k], hi[k]));
    (mid, mid)
}

/// **The least cell bound of one face against one reach in space**
/// (module docs): positive certifies the face clear of it.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn face_bound<'a, T: Decide<Value = T> + Bounds>(
    reach: &'a Stretch<T>,
    surface: &'a Surface<T>,
    bounds: Corners,
    extra: &'a dyn Fn(&Cell<T>) -> Option<T>,
    band: Band,
) -> Cleared<'a, T> {
    let read = |&(lo, hi): &Corners| {
        let cell = Cell::<T>::new(lo, hi);
        let inner = reach
            .bounds
            .iter()
            .map(|(_, b)| b.low(&cell))
            .reduce(|m, g| m.max(g))
            .unwrap_or_else(T::zero);
        let off = match (off_surface(surface, &cell), extra(&cell)) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        let halves = halves(lo, hi);
        Reading {
            inner,
            off,
            clear: off.map_or(inner, |off| inner.max(off)),
            width: certified_hi(cell.lever),
            halves,
            narrower: !halves.contains(&(lo, hi)),
        }
    };
    let cells = Allowed::fixed(CELL_BUDGET);
    clearance(bounds, FACE_CELL_FINE, box_middle, read, cells, band)
}

/// A box's two halves across its longest side.
fn halves(lo: [f64; 3], hi: [f64; 3]) -> [Corners; 2] {
    let k = (0..3)
        .max_by(|&i, &j| (hi[i] - lo[i]).total_cmp(&(hi[j] - lo[j])))
        .unwrap_or(0);
    let mid = geom::mid_param(lo[k], hi[k]);
    let (mut h1, mut l2) = (hi, lo);
    h1[k] = mid;
    l2[k] = mid;
    [(lo, h1), (l2, hi)]
}

/// **How surely a whole face lies inside a band's own material**: the
/// most of the core's strict upper bounds over the cells of the face's
/// box that may hold a point of its surface, `Ok` only when each of
/// those lies in the material by `escalate` — which puts every point of
/// the face there, the box holding the face.
///
/// # Errors
///
/// The cap that left the reading open: the face's `cells`, where they ran
/// out with no cell found at its floor, too fine to halve and neither off
/// the surface nor inside. `None` where one is, for a poison box and for
/// an empty core.
// sole-bounds: selection — the reach's inside reading of a face, a cell walk through `sure`. Each
// read selects whether a cell is off the surface, inside the core or halved, and any cell not
// certified ends the walk uncertified, so the face reads as a bound. Only a walk whose every cell
// is certain reads inside, and its depth is classified at the funnel
fn inside_bound<'a, T: Bounds>(
    cell_at: CellAt<T>,
    core: &'a [Bound<T>],
    surface: &'a Surface<T>,
    bounds: Corners,
    cells: Allowed,
    band: Band,
) -> Result<T, Open<'a>> {
    let refused = || -> Open<'a> { Box::new(|| None) };
    if core.is_empty() || bounds.0.iter().chain(&bounds.1).any(|x| x.is_nan()) {
        return Err(refused());
    }
    let read = move |&(lo, hi): &Corners| {
        let cell = cell_at(lo, hi);
        let inner = core
            .iter()
            .map(|b| b.high_strict(&cell))
            .reduce(|m, g| m.max(g))
            .unwrap_or_else(T::zero);
        let (off, deep) = (off_surface(surface, &cell), T::zero() - inner);
        let halves = halves(lo, hi);
        Reading {
            inner,
            off,
            clear: off.map_or(deep, |off| deep.max(off)),
            width: certified_hi(cell.lever),
            halves,
            narrower: !halves.contains(&(lo, hi)),
        }
    };
    let mut queue = VecDeque::from([bounds]);
    let mut most: Option<T> = None;
    let mut work = Counter::new(cells);
    let search = geom_core::work::Search::open();
    while let Some(cell) = queue.pop_front() {
        search.round();
        let Reading {
            inner,
            off,
            width,
            halves,
            ..
        } = read(&cell);
        if off.is_some_and(|off| sure(CELL_OFF_SURFACE, off, band)) {
            continue;
        }
        if sure(CELL_INSIDE, T::zero() - inner, band) {
            most = Some(most.map_or(inner, |m| m.max(inner)));
            continue;
        }
        work.spend(1);
        if !work.admits(1) {
            let left: Vec<Corners> = core::iter::once(cell).chain(queue).collect();
            return Err(Box::new(move || {
                let floor = leads_to_floor(left, &box_middle, &read, band);
                Stop::out_of(&work, floor).ran_out()
            }));
        }
        if fine(INSIDE_CELL_FINE, width, band) {
            return Err(refused());
        }
        queue.extend(halves);
    }
    most.ok_or_else(refused)
}

/// **The face's image in the sheet about `meridian`, its direction
/// unit**, read off topo's cover of the face ([`topo::face_cover`]): its
/// range along the axis, the nearest it stands from the axis line
/// ([`topo::face_nearest`]) and the farthest. `None` where the face has
/// no cover.
fn sheet_clip<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    meridian @ geom::Line { origin: o, dir: a }: geom::Line<T>,
    band: Band,
) -> Option<Rect<T>> {
    // cover-reader: refuses — a revolve face's cover and nearest distance in the sheet frame bound where the blend band can reach: a bigger cover meters more cells and refuses as uncertified sooner, never prunes a reachable face
    let cover = topo::face_cover(body, face, band).ok()?;
    let axis = geom::cover::Site::Line(meridian);
    let (z0, z1) = cover.range_along(o, a.get());
    // cover-reader: refuses — a revolve face's cover and nearest distance in the sheet frame bound where the blend band can reach: a bigger cover meters more cells and refuses as uncertified sooner, never prunes a reachable face
    let near = topo::face_nearest(body, face, &cover, &axis, band);
    let far = cover.farthest_from(&axis);
    Some([near, far, z0, z1])
}

/// **Whether the sheet rectangle `[ρ0, ρ1] × [z0, z1]` is empty**: a
/// width surely negative past the band's escalation ([`sure`]), the
/// meter's own reading of a cell. A width in the band, a touch, or one
/// the bracket cannot call leaves the rectangle to be metered.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn misses<T: Decide + Bounds>([r0, r1, z0, z1]: Rect<T>, band: Band) -> bool {
    sure(RECT_MISSES_R, r0 - r1, band) || sure(RECT_MISSES_Z, z0 - z1, band)
}

/// The one point in the middle of a sheet rectangle, as a rectangle.
fn rect_middle<T: Real>(&[r0, r1, z0, z1]: &Rect<T>) -> Rect<T> {
    let two = T::from_f64(2.0);
    let (r, z) = ((r0 + r1) / two, (z0 + z1) / two);
    [r, r, z, z]
}

/// A sheet rectangle's two halves across its longer side.
// sole-bounds: selection — which side of a rectangle is cut: cost alone, since the halves cover it
// either way
fn rect_halves<T: Bounds>([r0, r1, z0, z1]: Rect<T>) -> [Rect<T>; 2] {
    let two = T::from_f64(2.0);
    if certified_hi(r1 - r0) >= certified_hi(z1 - z0) {
        let m = (r0 + r1) / two;
        [[r0, m, z0, z1], [m, r1, z0, z1]]
    } else {
        let m = (z0 + z1) / two;
        [[r0, r1, z0, m], [r0, r1, m, z1]]
    }
}

/// **The least cell bound of one face against a circular reach, in the
/// reach's meridian sheet** (module docs): the face's surface read about
/// the reach's axis with its slack, over the sheet rectangle of the
/// face's box met with `image`, its cover's ([`sheet_clip`]). `None` where
/// the surface has no sheet form or a bound of the reach is not a sheet
/// bound.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn face_bound_in_sheet<'a, T: Decide<Value = T> + Bounds>(
    image: &dyn Fn() -> Option<Rect<T>>,
    reach: &'a Stretch<T>,
    surface: &Surface<T>,
    (lo, hi): Corners,
    extra: &'a dyn Fn(Rect<T>) -> Option<T>,
    band: Band,
) -> Option<Cleared<'a, T>> {
    let axis = reach.sheet?;
    let (f, slack) = sheet_fn(surface, axis, (reach.lo, reach.hi))?;
    let mut rect = sheet_box(axis, &Cell::<T>::new(lo, hi));
    // The face's image, where it has a cover.
    if let Some([r0, r1, z0, z1]) = image() {
        rect = [
            rect[0].max(r0),
            rect[1].min(r1),
            rect[2].max(z0),
            rect[3].min(z1),
        ];
    }
    if misses(rect, band) {
        // The face's image misses the reach's box: nothing to meter.
        return Some(Cleared {
            bound: band.escalate_width().at::<T>(),
            open: Box::new(|| None),
        });
    }
    // Whether a bound is a sheet bound does not hang on the rectangle.
    if reach
        .bounds
        .iter()
        .any(|(_, b)| b.low_in_sheet(rect).is_none())
    {
        return None;
    }
    let read = move |rect: &Rect<T>| {
        let inner = reach
            .bounds
            .iter()
            .filter_map(|(_, b)| b.low_in_sheet(*rect))
            .reduce(|m, g| m.max(g))
            .unwrap_or_else(T::zero);
        let (flo, fhi) = f.range(*rect);
        let off = flo.max(-fhi) - slack;
        let off = extra(*rect).map_or(off, |e| off.max(e));
        let diagonal = |[r0, r1, z0, z1]: Rect<T>| {
            certified_hi(((r1 - r0).powi(2) + (z1 - z0).powi(2)).sqrt())
        };
        let (width, halves) = (diagonal(*rect), rect_halves(*rect));
        Reading {
            inner,
            off: Some(off),
            clear: inner.max(off),
            width,
            halves,
            narrower: halves.iter().all(|half| diagonal(*half) < width),
        }
    };
    let cells = Allowed::fixed(CELL_BUDGET);
    Some(clearance(rect, RECT_FINE, rect_middle, read, cells, band))
}

/// One of a [`Bound`]'s readings at a point.
type BoundRead<T> = fn(&Bound<T>, Point3<T>) -> T;

/// The least strict and the most plain bound of a face's boundary places
/// ([`boundary_reading`]).
type BoundaryRead<T> = (T, T);

/// **A face's boundary read against a reach's core**, at
/// [`EDGE_SAMPLES`] places along each boundary edge, ends included:
/// the least strict bound ([`Bound::at_strict`]) of a place — negative,
/// it is in the band's material — and the most plain one
/// ([`Bound::at`]) — positive, it is out of it. `None` for a face with
/// no boundary place.
fn boundary_reading<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    core: &[Bound<T::Value>],
) -> Result<Option<BoundaryRead<T::Value>>, BlendError> {
    let f = body
        .face(face)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a face the band reach reads"))?;
    let most = |x: Point3<T::Value>, g: BoundRead<T::Value>| {
        core.iter()
            .map(|b| g(b, x))
            .reduce(|m, g| m.max(g))
            .unwrap_or_else(T::Value::zero)
    };
    let mut reading: Option<BoundaryRead<T::Value>> = None;
    let mut fold = |x: Point3<T>| {
        let x = x.map(Real::without_tangent);
        let (inner, outer) = (most(x, Bound::at_strict), most(x, Bound::at));
        reading = Some(reading.map_or((inner, outer), |(i, o)| (i.min(inner), o.max(outer))));
    };
    for (lp, l, _) in f.loops() {
        let first = match l.boundary {
            topo::LoopBoundary::Cycle { first } => first,
            topo::LoopBoundary::Empty { vertex } => {
                fold(point_of(body, vertex)?);
                continue;
            }
        };
        for he in body
            .loop_cycle(first)
            .ok_or_else(|| unwalked(EntityId::Loop(lp), "a face's cycle"))?
        {
            let edge = body
                .get_half_edge(he)
                .ok_or_else(|| unresolved(EntityId::HalfEdge(he), "a face's boundary"))?
                .edge;
            let (c, t0, t1) = carrier_of(body, edge)?;
            for i in 0..EDGE_SAMPLES {
                fold(c.eval(geom_brep::schedule_param(t0, t1, i, EDGE_SAMPLES)));
            }
        }
    }
    Ok(reading)
}

/// What a face is read against for the prism a straight band removes or
/// fills ([`prism_inside`]): the spine's unit direction, the cycles its
/// caps' meter read inside the sliver or those its strip meter read
/// inside one support's strip, whether the section is convex (with that
/// support's side dropped, for the strip's), the depth of a curve over a
/// parameter range inside the band's exact core ([`curve_in_core`]),
/// and, for the strip's, the depth of a curve inside the core less its
/// side and, where the face lies in [`StripCore::along`], that support's
/// unit normal.
struct Prism<'a, T: Real> {
    tau: Vec3<T>,
    rings: &'a [(TakenRing, T)],
    convex: bool,
    in_core: &'a CurveDepth<'a, T>,
    strip: Option<(&'a CurveDepth<'a, T>, Option<Vec3<T>>)>,
}

/// The depth of a curve over a parameter range inside a core.
type CurveDepth<'a, T> = dyn Fn(&Curve3<T>, (T, T)) -> Result<Depth<T>, Stop> + 'a;

/// **A depth read inside a band's material**: a lower bound, and what
/// more work may still have made of it.
#[derive(Clone, Copy, Debug)]
struct Depth<T> {
    deep: T,
    /// The cap that ran out on a part of the reading.
    open: Option<RanOut>,
    /// The depth of the parts that settled, where there are any: no work
    /// takes the whole deeper than they are.
    settled: Option<T>,
}

impl<T: Real> Depth<T> {
    /// A depth that no more work deepens.
    fn settled(deep: T) -> Self {
        Self {
            deep,
            open: None,
            settled: Some(deep),
        }
    }

    /// The depth of the two together, the lesser.
    fn and(self, other: Self) -> Self {
        Self {
            deep: self.deep.min(other.deep),
            open: self.open.or(other.open),
            settled: match (self.settled, other.settled) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            },
        }
    }

    /// What is left of it once the whole is charged `cost`.
    fn less(self, cost: T) -> Self {
        Self {
            deep: self.deep - cost,
            open: self.open,
            settled: self.settled.map(|deep| deep - cost),
        }
    }
}

// sole-bounds: selection — which of two words a depth that does not certify is told by; the depth is
// read where it is and no bound moves
impl<T: Bounds> Depth<T> {
    /// The cap to tell, of a depth that does not certify: none where the
    /// settled parts alone refuse it, whatever the rest would say.
    fn ran_out(self, band: Band) -> Option<RanOut> {
        self.open
            .filter(|_| self.settled.is_none_or(|deep| certain(deep, band)))
    }
}

/// Why a face or an edge has no depth inside a band's material: its
/// reading stopped, or the request is refused over it.
enum NoDepth {
    Stopped(Stop),
    Refused(BlendError),
}

impl From<Stop> for NoDepth {
    fn from(stop: Stop) -> Self {
        Self::Stopped(stop)
    }
}

impl From<BlendError> for NoDepth {
    fn from(error: BlendError) -> Self {
        Self::Refused(error)
    }
}

/// A depth or how its reading stopped, a refused request apart.
fn inside_or_stop<T>(
    depth: Result<Depth<T>, NoDepth>,
) -> Result<Result<Depth<T>, Stop>, BlendError> {
    match depth {
        Ok(depth) => Ok(Ok(depth)),
        Err(NoDepth::Stopped(stop)) => Ok(Err(stop)),
        Err(NoDepth::Refused(error)) => Err(error),
    }
}

/// How many pieces one edge may be cut into against a core
/// ([`curve_in_core`]), to certify it and then to tighten its depth: a
/// cost ceiling, as [`CELL_BUDGET`] is, which decides only how far an
/// edge is chased.
// work-bound: cap — refuses as `BlendError::ReachSpent`, or the depth stands looser; the size that builds in its place turns on it too
const EDGE_PIECES: Cap = Cap::new(
    &Counted {
        name: "blend_reach_edge_pieces",
        unit: "pieces of an edge beside a band",
    },
    1024,
);

/// Certify `k` at `deep`, keeping the deepest of its certifications.
fn certify<K: Ord, T: Real>(all: &mut BTreeMap<K, T>, k: K, deep: T) {
    all.entry(k)
        .and_modify(|d| *d = d.max(deep))
        .or_insert(deep);
}

/// **How deep inside a straight band's exact core every point of the
/// curve `eval` over `[t0, t1]` lies**: positive when certified, and
/// then a lower bound on each point's distance from the core's
/// complement.
///
/// The curve is cut into pieces by parameter; a piece of parameter width
/// `w` lies within `σ·w/2` of the point at its middle parameter, `σ` the
/// bound `speed` on the carrier's speed, so in that point's box widened
/// by that much, over which [`Bound::high_strict`] bounds each core bound
/// from above. A piece that does not certify is halved until it does, its radius
/// falls within the band's `escalate`, or its `allowed` pieces
/// ([`EDGE_PIECES`]) are spent.
/// What pieces remain then tighten the reading, the least of the
/// pieces' depths: the shallowest piece is halved while its radius
/// exceeds an eighth of its depth, each half reading the lesser of its
/// own bound and its parent's, both of which hold over it.
///
/// # Errors
///
/// [`Stop::Floor`] for a piece at that radius; [`Stop::Spent`] where the
/// pieces run out first and no such piece is found; [`Stop::Unread`] for
/// an empty core. Out of pieces while tightening, the depth stands and
/// says so ([`Depth::open`]).
// sole-bounds: selection — the reach's inside reading of an edge, a walk over parameter pieces
// through `sure`, as `inside_bound` walks a face's cells. Each read selects whether a piece is
// inside the core or halved, and any piece not certified ends the walk uncertified, so the face the
// edge bounds reads as a bound. Only a walk whose every piece is certain reads inside, and the
// depth it reports is one term of `prism_inside`'s reading, which `sure` decides and the funnel
// classifies. The tightening that follows reads each certified piece's upper end only to choose
// which piece to halve and when to stop, a cost choice: every piece it leaves holds a bound that
// already certified it
fn curve_in_core<T: Bounds>(
    cell_at: CellAt<T>,
    speed: T,
    eval: &dyn Fn(T) -> Point3<T>,
    (t0, t1): (T, T),
    core: &[Bound<T>],
    allowed: Allowed,
    band: Band,
) -> Result<Depth<T>, Stop> {
    if core.is_empty() {
        return Err(Stop::Unread);
    }
    let half = T::from_f64(0.5);
    // A piece's greatest core bound over its box, whose radius is its width.
    let read = |&(a, b): &(T, T)| {
        let mid = (a + b) * half;
        let m = eval(mid);
        let r = certified_hi(speed * (b - a).abs() * half);
        let cell = cell_at(
            [m.x, m.y, m.z].map(|x| certified_lo(x) - r),
            [m.x, m.y, m.z].map(|x| certified_hi(x) + r),
        );
        let inner = core
            .iter()
            .map(|g| g.high_strict(&cell))
            .reduce(|m, g| m.max(g))
            .unwrap_or_else(T::zero);
        let length = |a: T, b: T| certified_hi((b - a).abs());
        Reading {
            inner,
            off: None,
            clear: T::zero() - inner,
            width: r,
            halves: [(a, mid), (mid, b)],
            narrower: length(a, mid).max(length(mid, b)) < length(a, b),
        }
    };
    let mut queue = VecDeque::from([(t0, t1)]);
    let mut pieces: Vec<(T, T, T, f64)> = Vec::new();
    let mut work = Counter::new(allowed);
    let search = geom_core::work::Search::open();
    while let Some(piece @ (a, b)) = queue.pop_front() {
        search.round();
        let reading = read(&piece);
        if sure(EDGE_INSIDE, reading.clear, band) {
            pieces.push((a, b, reading.inner, reading.width));
            continue;
        }
        work.spend(1);
        if !work.admits(1) {
            let left = core::iter::once(piece).chain(queue).collect();
            let middle = |&(a, b): &(T, T)| ((a + b) * half, (a + b) * half);
            let floor = leads_to_floor(left, &middle, &read, band);
            return Err(Stop::out_of(&work, floor));
        }
        if fine(EDGE_FINE, reading.width, band) {
            return Err(Stop::Floor);
        }
        queue.extend(reading.halves);
    }
    let open = loop {
        let Some((i, &(a, b, inner, r))) = pieces
            .iter()
            .enumerate()
            .max_by(|x, y| certified_hi(x.1.2).total_cmp(&certified_hi(y.1.2)))
        else {
            break None;
        };
        // A piece settles once it is fine or its reading is well clear
        // of its size: either stops the refinement, so which readings
        // follow, and both are marked. Out of pieces nothing follows,
        // and the same two say only whether that is why.
        let well_clear = 8.0 * r <= -certified_hi(inner);
        if !work.admits(1) {
            break Stop::out_of(&work, at_floor(r, band) || well_clear).ran_out();
        }
        if fine(EDGE_SETTLED_FINE, r, band) || geom_core::k_stats::mark_outcome(SETTLED, well_clear)
        {
            break None;
        }
        work.spend(1);
        pieces.swap_remove(i);
        let mid = (a + b) * half;
        for (p, q) in [(a, mid), (mid, b)] {
            let own = read(&(p, q));
            pieces.push((p, q, own.inner.min(inner), own.width));
        }
    };
    pieces
        .iter()
        .map(|p| p.2)
        .reduce(|m, g| m.max(g))
        .map(|m| T::zero() - m)
        .map(|deep| Depth {
            deep,
            open,
            settled: open.is_none().then_some(deep),
        })
        .ok_or(Stop::Floor)
}

/// **How surely a face lies wholly inside the prism a straight band
/// removes or fills**: positive when it certainly does, and then a
/// lower bound on how far inside. A [`Stop`] when no depth is read:
/// [`Stop::Unread`] for a face not of the shape the reading takes, and
/// otherwise the stop of the first edge that does not certify. A ring's
/// edge or a curved one at its floor refuses the reading by itself. A
/// straight one does not: it is still taken where other edges certify both
/// its ends, so it tells its stop only once they have been read. An edge
/// at its cap that comes first is told as the cap, though a later one may
/// stand at its floor: the reading ends there and does not know.
///
/// The band's material `M` is the prism over its cross-section `S⊥`
/// along the spine `τ`, between the two cap planes. A point is
/// certified at depth `δ` when it lies between the cap planes and its
/// projection along `τ` lies at least `δ` inside `S⊥`. Each edge of the
/// face's boundary is certified one of three ways:
/// - an edge of one of the `rings`: on a cap of normal `n`, at its depth
///   in the cap times `|n·τ|`; on a support's strip, read in the core
///   less that support's side ([`Prism`]'s `strip`);
/// - an edge read inside the band's exact core ([`edge_in_core`]);
/// - a line `u → w` along `d` between two certified vertices, each of
///   whose points lies between the cap planes and within
///   `|w − u|·|d × τ|` of an end's projection (the lines' slack).
///
/// The face then reads at the least of those depths:
/// - less the slack, on a plane whose `|n·τ|` is certainly positive
///   (`by_boundary`, the caller's reading): it
///   projects one-to-one onto `S⊥`'s plane, onto the region its boundary
///   encloses there, and each component of `S⊥`'s points deeper than
///   `δ` is simply connected (`S⊥`'s complement is connected), so holds
///   all it encloses;
/// - less the slack and its box's diagonal times `|a × τ|`, on a surface
///   ruled along `a` (a cylinder's axis, or a plane's direction nearest
///   `τ`, for which `|a × τ| = |n·τ|`): each point lies on an `a`-line
///   between two points of its boundary;
/// - as it is, where `S⊥` is `convex`: depth inside a convex set is
///   concave, and each point of a line or a face is a convex combination
///   of boundary points.
///
/// **On a support's strip** `S⊥` is `S⁺`, the section of the core less
/// that support's side; every edge not on a ring is read in the whole
/// core. Where the support's normal `ν` is given, a line's or a ruling's
/// slack along `d` is the lesser of `|d × τ|` and `2·|d × ν|` per unit
/// of its length.
fn prism_inside<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T::Value>,
    (flo, fhi): ([f64; 3], [f64; 3]),
    prism: &Prism<'_, T::Value>,
    by_boundary: bool,
) -> Result<Depth<T::Value>, NoDepth> {
    let Prism {
        tau,
        rings,
        convex,
        strip,
        ..
    } = *prism;
    if rings.is_empty() || flo.iter().chain(&fhi).any(|x| !x.is_finite()) {
        return Err(Stop::Unread.into());
    }
    let nu = strip.and_then(|(_, nu)| nu);
    // How far a line or ruling strays per unit of its length, from its
    // misalignment with `τ` and with `ν`.
    let charge = |off_tau: T::Value, off_nu: &dyn Fn(Vec3<T::Value>) -> T::Value| {
        nu.map_or(off_tau, |nu| {
            off_tau.min(T::Value::from_f64(2.0) * off_nu(nu))
        })
    };
    let stray = |a: Vec3<T::Value>| {
        let a = a.normalize();
        charge(a.cross(tau).norm(), &|nu| a.cross(nu).norm())
    };
    // The ruling's stray, or `None` for a plane read by its boundary: a
    // plane is ruled along its direction nearest `τ`, or nearest `ν`.
    let ruled = match surface {
        Surface::Cylinder { frame, .. } => {
            let axis = frame.axis();
            Some(stray(axis))
        }
        Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            (!by_boundary).then(|| {
                let n = normal.normalize();
                charge(n.dot(tau).abs(), &|nu| n.dot(nu).abs())
            })
        }
        _ => return Err(Stop::Unread.into()),
    };
    let mut edges = BTreeMap::new();
    let mut vertices = BTreeMap::new();
    let with = |all: Option<Depth<T::Value>>, depth| Some(all.map_or(depth, |all| all.and(depth)));
    let mut least: Option<Depth<T::Value>> = None;
    for (r, ring_depth) in rings {
        let Some(walk) = loop_walk(body, r.ring) else {
            return Err(Stop::Unread.into());
        };
        match (r.on, strip) {
            (RingOn::Cap { .. }, None) => {
                let Surface::Plane { frame, .. } = surface_of(body, r.face)?.projected() else {
                    return Err(Stop::Unread.into());
                };
                let normal = frame.axis();
                let deep = (T::Value::zero() - *ring_depth) * normal.normalize().dot(tau).abs();
                least = with(least, Depth::settled(deep));
                for (_, start, edge) in walk {
                    certify(&mut edges, edge, deep);
                    certify(&mut vertices, start, deep);
                }
            }
            (RingOn::Strip, Some((beside, _))) => {
                for (he, u, edge) in walk {
                    let w = body
                        .half_edge_end(he)
                        .ok_or_else(|| unresolved(EntityId::HalfEdge(he), "a ring edge's end"))?;
                    let carrier = carrier_value(body, edge)?;
                    let depth = edge_in_core(body, &carrier, [u, w], beside, &mut vertices)?;
                    least = with(least, depth);
                    certify(&mut edges, edge, depth.deep);
                }
            }
            _ => return Err(Stop::Unread.into()),
        }
    }
    let Some(mut least) = least else {
        return Err(Stop::Unread.into());
    };
    let f = body
        .face(face)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a face the band reach reads"))?;
    // Every edge but a line first: its ends certify the lines.
    let mut lines = Vec::new();
    for (lp, _, _) in f.loops() {
        let Some(walk) = loop_walk(body, lp) else {
            return Err(Stop::Unread.into());
        };
        for (he, u, edge) in walk {
            if let Some(&deep) = edges.get(&edge) {
                least.deep = least.deep.min(deep);
                continue;
            }
            let w = body
                .half_edge_end(he)
                .ok_or_else(|| unresolved(EntityId::HalfEdge(he), "a face edge's end"))?;
            let carrier = carrier_value(body, edge)?;
            if let Some(geom::Line { dir, .. }) = carrier.0.as_line() {
                lines.push((carrier, u, w, dir));
                continue;
            }
            let depth = edge_in_core(body, &carrier, [u, w], prism.in_core, &mut vertices)?;
            least = least.and(depth);
        }
    }
    // A line between two certified vertices takes the slack; any other
    // is read in the core, its ends certified with it, or waits for its
    // ends.
    let certified =
        |v: &BTreeMap<VertexKey, T::Value>, u, w| v.get(&u).copied().zip(v.get(&w).copied());
    let mut pending = Vec::new();
    for (carrier, u, w, dir) in lines {
        if certified(&vertices, u, w).is_some() {
            pending.push((u, w, dir, Stop::Floor));
            continue;
        }
        match edge_in_core(body, &carrier, [u, w], prism.in_core, &mut vertices) {
            Ok(depth) => {
                least = least.and(depth);
            }
            Err(NoDepth::Stopped(stop)) => pending.push((u, w, dir, stop)),
            Err(refused) => return Err(refused),
        }
    }
    let mut slack = T::Value::zero();
    for (u, w, dir, stop) in pending {
        let Some((du, dw)) = certified(&vertices, u, w) else {
            return Err(stop.into());
        };
        least.deep = least.deep.min(du).min(dw);
        let run = (point_value(body, w)? - point_value(body, u)?).norm();
        slack = slack.max(run * stray(dir.get()));
    }
    if convex {
        return Ok(least);
    }
    let Some(tilt) = ruled else {
        return Ok(least.less(slack));
    };
    let diagonal = (box_corner::<T::Value>(fhi) - box_corner(flo)).norm();
    Ok(least.less(slack).less(diagonal * tilt))
}

/// **An edge read inside a straight band's exact core**, or the core
/// less a support's side: its depth (`in_core`), its ends `u` and `w`
/// certified at that depth less each one's distance from the carrier's
/// nearer end — every point of the curve lies at that depth, and depth
/// is 1-Lipschitz — and how the reading stopped when the curve is not
/// certified.
fn edge_in_core<T: Decide>(
    body: &Body<T>,
    (c, t0, t1): &(Curve3<T::Value>, T::Value, T::Value),
    ends: [VertexKey; 2],
    in_core: &CurveDepth<'_, T::Value>,
    vertices: &mut BTreeMap<VertexKey, T::Value>,
) -> Result<Depth<T::Value>, NoDepth> {
    let depth = in_core(c, (*t0, *t1))?;
    let (a, b) = (c.eval(*t0), c.eval(*t1));
    for v in ends {
        let p = point_value(body, v)?;
        certify(vertices, v, depth.deep - (p - a).norm().min((p - b).norm()));
    }
    Ok(depth)
}

/// **The request's three-way verdict**, over every face and end-face
/// cycle that predicate 2's reach and a cut-off's end-face meter read
/// not clear. A crossing refuses at once, nothing outranking it; a bound
/// outranks an inside reading; so the request reads wholly inside only
/// when every reading that is not clear does, whatever order the faces
/// and cycles are read in. Of several bounds it names the least margin,
/// and of several inside readings the shallowest, which bounds the depth
/// of every one; a tie on the margin's upper end names the least entity
/// ([`entity_order`]), so the refusal is the same in every read order.
/// A bound at its floor outranks one whose work ran out
/// ([`BlendError::ReachSpent`]), whatever their margins: every face has to
/// clear, so no more work would build the request. That ranks the
/// readings that come here. An in-band clearance refuses before it does,
/// at the face it is read on ([`clearance_sign`]), so there the word
/// follows the order of the faces, and a later one at its floor is not
/// asked.
///
/// A request asked only whether it builds ([`Ask::Whether`]) is not
/// metered past its first bound: that settles it as every bound does.
///
/// An inside reading the carve consumes is a cycle on a straight band's
/// cap or support strip ([`TakenRing`]), a face of the prism over such rings
/// ([`prism_inside`]) or a face inside a straight band's exact core:
/// only when every inside reading is one does the request build
/// ([`Consumed`]); otherwise it refuses `WhollyInside`.
pub(crate) struct Unclear<T: Real> {
    ask: Ask,
    bound: Option<(T, BlendError)>,
    inside: Option<(T, BlendError)>,
    /// Each cycle taken, with its depth.
    rings: Vec<(TakenRing, T)>,
    faces: Vec<(FaceKey, EdgeKey)>,
    unconsumed: bool,
}

/// **What a request is asked**: the refusal it owes, or only whether it
/// builds. The two agree on whether it does, over every request; they
/// differ in what a refusal costs, since naming the worst reading takes
/// every one, each up to [`CELL_BUDGET`] cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ask {
    /// The refusal, naming the worst of what it read: a blend door's.
    Refusal,
    /// Whether it builds: a try's (`build::answered`), whose refusal
    /// may name any reading that is not clear, and says the floor of one
    /// whose work ran out.
    Whether,
}

/// **A cycle a straight band takes, read wholly inside the face it lies
/// on's part of the band's region**: the crease whose band removes or
/// buries it, that face, the cycle, and where it lies ([`RingOn`]). Its
/// depth is read beside it ([`Unclear::taken_ring`]) and ends with the
/// verdict.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TakenRing {
    pub(crate) crease: EdgeKey,
    pub(crate) face: FaceKey,
    pub(crate) ring: LoopKey,
    pub(crate) on: RingOn,
}

/// Where a [`TakenRing`] lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RingOn {
    /// On a cap, inside its sliver, which was read as its exact triangle
    /// (`convex`) or not.
    Cap { convex: bool },
    /// On a support, inside the strip the band takes off it.
    Strip,
}

/// **What a request whose verdict is inside consumes**: the cycles
/// taken ([`TakenRing`]) and the faces read wholly inside the material
/// a straight band removes or fills, each with the crease of every band it was read
/// inside, and the refusal they would owe were the carve not to take
/// them ([`BlendError::WhollyInside`], the shallowest). A selection: it
/// holds no number.
pub(crate) struct Consumed {
    pub(crate) rings: Vec<TakenRing>,
    /// Each face and a crease whose band's material it was read in.
    pub(crate) read: Vec<(FaceKey, EdgeKey)>,
    pub(crate) refusal: BlendError,
}

/// A total order on the entities refusals name: by kind, then by key.
fn entity_order(a: EntityId, b: EntityId) -> core::cmp::Ordering {
    use EntityId as E;
    let kind = |x: EntityId| match x {
        E::Solid(_) => 0,
        E::Shell(_) => 1,
        E::Face(_) => 2,
        E::Loop(_) => 3,
        E::HalfEdge(_) => 4,
        E::Edge(_) => 5,
        E::Vertex(_) => 6,
    };
    match (a, b) {
        (E::Solid(x), E::Solid(y)) => x.cmp(&y),
        (E::Shell(x), E::Shell(y)) => x.cmp(&y),
        (E::Face(x), E::Face(y)) => x.cmp(&y),
        (E::Loop(x), E::Loop(y)) => x.cmp(&y),
        (E::HalfEdge(x), E::HalfEdge(y)) => x.cmp(&y),
        (E::Edge(x), E::Edge(y)) => x.cmp(&y),
        (E::Vertex(x), E::Vertex(y)) => x.cmp(&y),
        _ => kind(a).cmp(&kind(b)),
    }
}

/// The entity a reach or end-face refusal names.
fn named(e: &BlendError) -> Option<EntityId> {
    match *e {
        BlendError::FaceClearance { at, .. }
        | BlendError::ReachSpent { at, .. }
        | BlendError::WhollyInside { at, .. } => Some(at),
        BlendError::RingClearance { face, .. } => Some(EntityId::Face(face)),
        _ => None,
    }
}

/// Whether `(margin, refusal)` takes the place of `held`: its margin's
/// upper end on the `better` side, or equal and naming a lesser entity.
// sole-bounds: selection — whether a reading takes the place of the one `Unclear` holds for its
// rank: the upper end of its margin on the better side, or equal and naming a lesser entity. It
// only chooses which already-classified refusal of one rank the request reports; whether the
// request refuses, and as what, is fixed before it runs, so it inherits `impl<T: Bounds>
// Unclear<T>`'s disposition and no other
fn displaces<T: Bounds>(
    held: Option<&(T, BlendError)>,
    margin: T,
    refusal: &BlendError,
    better: core::cmp::Ordering,
) -> bool {
    let Some((m, r)) = held else {
        return true;
    };
    match certified_hi(margin).total_cmp(&certified_hi(*m)) {
        core::cmp::Ordering::Equal => match (named(refusal), named(r)) {
            (Some(a), Some(b)) => entity_order(a, b).is_lt(),
            _ => false,
        },
        o => o == better,
    }
}

impl<T: Real> Unclear<T> {
    /// These readings on the value channel: which refusal is named and
    /// what is consumed are selections, read off the values.
    fn projected(self) -> Unclear<T::Value> {
        let value = |(margin, refusal): (T, BlendError)| (margin.without_tangent(), refusal);
        Unclear {
            ask: self.ask,
            bound: self.bound.map(value),
            inside: self.inside.map(value),
            rings: self
                .rings
                .into_iter()
                .map(|(ring, depth)| (ring, depth.without_tangent()))
                .collect(),
            faces: self.faces,
            unconsumed: self.unconsumed,
        }
    }
}

// sole-bounds: selection — the request's three-way verdict. Its reads only choose which of several
// readings of one rank is named (the least bound, the shallowest inside). The rank, crossing over
// bound over inside, is fixed by which method recorded each reading, and every margin it names was
// classified at the funnel
impl<T: Bounds> Unclear<T> {
    /// Nothing read yet.
    pub(crate) const fn new() -> Self {
        Self {
            ask: Ask::Refusal,
            bound: None,
            inside: None,
            rings: Vec::new(),
            faces: Vec::new(),
            unconsumed: false,
        }
    }

    /// These readings, for a request asked `ask`.
    pub(crate) fn asked(mut self, ask: Ask) -> Self {
        self.ask = ask;
        self
    }

    /// Whether what is read already is all that is asked: a bound
    /// refuses whatever else is read.
    fn settled(&self) -> bool {
        self.ask == Ask::Whether && self.bound.is_some()
    }

    /// The cap to tell, `open` asked only where the refusal is read: a
    /// request asked whether it builds is refused alike either way.
    fn told(&self, open: impl FnOnce() -> Option<RanOut>) -> Option<RanOut> {
        match self.ask {
            Ask::Refusal => open(),
            Ask::Whether => None,
        }
    }

    /// A reading certified neither clear, nor inside, nor crossing, its
    /// margin `margin`.
    pub(crate) fn bound(&mut self, margin: T, refusal: BlendError) {
        let spent = |e: &BlendError| matches!(e, BlendError::ReachSpent { .. });
        let takes = match self.bound.as_ref().map(|(_, held)| spent(held)) {
            Some(held) if held != spent(&refusal) => held,
            _ => displaces(
                self.bound.as_ref(),
                margin,
                &refusal,
                core::cmp::Ordering::Less,
            ),
        };
        if takes {
            self.bound = Some((margin, refusal));
        }
    }

    /// A reading certified wholly inside, `margin` its (negative) depth,
    /// that the carve does not consume.
    pub(crate) fn unconsumed_inside(&mut self, margin: T, refusal: BlendError) {
        self.unconsumed = true;
        self.deepen(margin, refusal);
    }

    /// A cycle certified wholly inside a straight band's cap sliver or
    /// support strip, which the carve consumes with the feature it
    /// bounds: `depth` is negative, its size a lower bound on the cycle's
    /// distance from that part's boundary in the face's plane.
    pub(crate) fn taken_ring(&mut self, ring: TakenRing, depth: T, refusal: BlendError) {
        self.rings.push((ring, depth));
        self.deepen(depth, refusal);
    }

    /// A face certified wholly inside the prism the band of `crease`
    /// removes or fills ([`prism_inside`], or its exact core), which the
    /// carve consumes.
    fn prism_face(&mut self, face: FaceKey, crease: EdgeKey, depth: T, refusal: BlendError) {
        if !self.faces.contains(&(face, crease)) {
            self.faces.push((face, crease));
        }
        self.deepen(depth, refusal);
    }

    /// The cycles taken so far, each with its depth.
    fn taken(&self) -> &[(TakenRing, T)] {
        &self.rings
    }

    fn deepen(&mut self, margin: T, refusal: BlendError) {
        if displaces(
            self.inside.as_ref(),
            margin,
            &refusal,
            core::cmp::Ordering::Greater,
        ) {
            self.inside = Some((margin, refusal));
        }
    }

    /// The request's refusal — a bound if any, else wholly inside where
    /// an inside reading is one the carve does not consume — or what it
    /// consumes (`None` where no reading was inside: every consumed
    /// reading is an inside one).
    ///
    /// # Errors
    ///
    /// That refusal.
    pub(crate) fn verdict(self) -> Result<Option<Consumed>, BlendError> {
        if let Some((_, refusal)) = self.bound {
            return Err(refusal);
        }
        match self.inside {
            None => Ok(None),
            Some((_, refusal)) if self.unconsumed => Err(refusal),
            Some((_, refusal)) => Ok(Some(Consumed {
                rings: self.rings.into_iter().map(|(ring, _)| ring).collect(),
                read: self.faces,
                refusal,
            })),
        }
    }
}

/// **The junctions where a band runs on into the next link's through
/// their shared section**: those on two support pairs, by the junction
/// verdict ([`SupportPairs`]). A junction on one pair is no section, the
/// two links' bands being one surface through it.
///
/// # Errors
///
/// [`junction_pairs`]'s.
fn section_vertices<T: Real, B>(
    body: &Body<T>,
    chains: &[Chain<T, B>],
) -> Result<Vec<VertexKey>, BlendError> {
    let mut sections = Vec::new();
    for c in chains {
        let links: Vec<&Link<T, B>> = c.links().collect();
        for j in &c.junctions {
            if junction_pairs(body, links[j.arriving], links[j.leaving])? == SupportPairs::Two {
                sections.push(j.vertex);
            }
        }
    }
    Ok(sections)
}

/// **What the material a concave band adds does to another piece of the
/// body**, where it is not certified clear of it: the band, by where its
/// supports meet, and a face of the other piece. There is one for each pair
/// of pieces ([`Neighbours`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Neighbour {
    pub(crate) band: Meet,
    /// The other solid.
    pub(crate) solid: SolidKey,
    /// A face of it as the request finds it: one that reaches into the band's
    /// material, or any where that solid holds the material whole.
    pub(crate) face: FaceKey,
    /// Whether the two materials certainly overlap; otherwise whether they do
    /// was not decided.
    pub(crate) overlaps: bool,
}

/// **The pieces a request leaves the body in**: its solids, those that a band
/// on both fuses being one, named by one of them.
struct Pieces {
    fused: BTreeMap<SolidKey, SolidKey>,
    /// Per chain, a contact's among them, the solid and face of a support.
    supports: Vec<(SolidKey, FaceKey)>,
}

impl Pieces {
    /// The pieces that `chains` and `contacts` leave.
    fn left_by<T: Real>(
        body: &Body<T>,
        (chains, contacts): (&[Chain<T>], &[[ContactLink<T>; 2]]),
    ) -> Self {
        let faces = |ci: usize| match chains.get(ci) {
            Some(chain) => [chain.first().face_a, chain.first().face_b],
            None => {
                let link = &contacts[ci - chains.len()][0];
                [link.face_a, link.face_b]
            }
        };
        let mut all = Self {
            fused: BTreeMap::new(),
            supports: Vec::new(),
        };
        for ci in 0..chains.len() + contacts.len() {
            let [a, b] = faces(ci).map(|face| {
                let solid = body
                    .solid_of_face(face)
                    .unwrap_or_else(|| unreachable!("{face:?}, a band's support, is a live face"));
                (solid, face)
            });
            let (into, from) = (all.of(a.0), all.of(b.0));
            for (_, piece) in all.fused.iter_mut().filter(|(_, piece)| **piece == from) {
                *piece = into;
            }
            all.fused.insert(from, into);
            all.supports.push(a);
        }
        all
    }

    /// The piece `solid` is of.
    fn of(&self, solid: SolidKey) -> SolidKey {
        self.fused.get(&solid).copied().unwrap_or(solid)
    }

    /// The piece that chain `ci` blends.
    fn own(&self, ci: usize) -> SolidKey {
        self.of(self.supports[ci].0)
    }

    /// A support of chain `ci`, and the solid it is of.
    fn support(&self, ci: usize) -> (SolidKey, FaceKey) {
        self.supports[ci]
    }
}

/// A request's reaches, and the pieces they are on.
struct AmongPieces<'a, T: Real> {
    pieces: &'a Pieces,
    reaches: &'a [Stretch<T>],
}

impl<T: Real> Clone for AmongPieces<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for AmongPieces<'_, T> {}

// sole-bounds: selection — `leaves` reads the certified ends of two boxes, which say whether they may
// meet; one that may costs a certain overlap its certainty, never the other way
impl<T: Bounds> AmongPieces<'_, T> {
    /// **Whether the request leaves what `solid` has in the box `at` as it
    /// is**: a band changes its own piece within its reach alone, so nothing
    /// that no reach on that piece comes to is changed, whichever of the
    /// piece's faces and features it is of.
    fn leaves(&self, solid: SolidKey, (lo, hi): &Corners) -> bool {
        let piece = self.pieces.of(solid);
        let on_it = |r: &&Stretch<T>| self.pieces.own(r.chain) == piece;
        !self.reaches.iter().filter(on_it).any(|r| {
            let (rlo, rhi) = (r.lo.to_array(), r.hi.to_array());
            (0..3).all(|k| !(hi[k] < certified_lo(rlo[k]) || certified_hi(rhi[k]) < lo[k]))
        })
    }
}

/// Each [`Neighbour`] found, by the band's piece and the other one.
#[derive(Default)]
struct Neighbours(BTreeMap<(SolidKey, SolidKey), Neighbour>);

impl Neighbours {
    /// Whether one is held of chain `ci`'s piece and `solid`'s.
    fn hold(&self, pieces: &Pieces, ci: usize, solid: SolidKey) -> bool {
        self.0.contains_key(&(pieces.own(ci), pieces.of(solid)))
    }

    /// `more`, of a band of chain `ci`, kept: one for each pair of pieces, an
    /// overlap in place of a reading that was not decided.
    fn note(&mut self, pieces: &Pieces, ci: usize, more: Neighbour) {
        let held = self
            .0
            .entry((pieces.own(ci), pieces.of(more.solid)))
            .or_insert(more);
        if more.overlaps && !held.overlaps {
            *held = more;
        }
    }
}

/// A chain, its band by where its supports meet, and a point of what it adds
/// ([`added_points`]).
type AddedPoint<T> = (usize, Meet, Point3<T>);

/// **A point of the material each concave band adds**, by its chain: one
/// inside the section at the middle of its first link ([`Station::within`]). No face of a piece
/// that holds a band's material whole meets the band, so no reading of faces
/// finds it. A face is passed over where its box meets no reach's, so the
/// reaches' boxes have to hold all that a band adds. Then no face of the piece
/// that is read clear or passed over has a point of the material, and where
/// each is one or the other the piece holds all of the material or none.
fn added_points<T: Decide>(
    body: &Body<T>,
    (chains, contacts): (&[Chain<T>], &[[ContactLink<T>; 2]]),
) -> Result<Vec<AddedPoint<T>>, BlendError> {
    let mut points = Vec::new();
    for (ci, chain) in chains.iter().enumerate() {
        let link = chain.first();
        if link.convexity == Convexity::Concave {
            let (carrier, t0, t1) = carrier_of(body, link.edge())?;
            let at = station(link, carrier.eval(geom::mid_param(t0, t1)))?;
            points.push((ci, link.meet(), at.within()));
        }
    }
    for (k, [link, _]) in contacts.iter().enumerate() {
        let [e0, e1] = link.site.ends;
        let at = station(link, e0.point.mid(e1.point))?;
        points.push((chains.len() + k, link.meet(), at.within()));
    }
    Ok(points)
}

/// What a request whose reach is read consumes, and what its bands do to the
/// other pieces of the body.
pub(crate) struct Reached {
    pub(crate) consumed: Option<Consumed>,
    pub(crate) neighbours: Vec<Neighbour>,
}

/// **Every reach of a request**: one per corner patch, straight link and
/// contact crescent, per turn that points in, and per piece of a circular
/// one (module docs). `taken` are the rings the request takes off its
/// supports' strips.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn reaches<T: Decide + Bounds>(
    body: &Body<T>,
    (chains, contacts, mixed, turns, rounds): Request<'_, T>,
    taken: &[LoopKey],
    (ball, kind): (Size<T>, BlendKind),
    band: Band,
) -> Result<Vec<Stretch<T>>, BlendError> {
    let all: Vec<(usize, &Link<T>)> = chains
        .iter()
        .enumerate()
        .flat_map(|(ci, c)| c.links().map(move |l| (ci, l)))
        .collect();
    let mut requested: Vec<EdgeKey> = all.iter().map(|(_, l)| l.edge()).collect();
    requested.sort_unstable();
    let at = |v: VertexKey| -> Vec<(usize, &Link<T>)> {
        all.iter()
            .filter(|(_, l)| l.start() == v || l.end() == v)
            .copied()
            .collect()
    };
    // Corner patches first: a link's window ends at its corner's.
    let mut reaches: Vec<Stretch<T>> = Vec::new();
    let mut corners: Vec<(VertexKey, Vec<PatchEnd<T>>)> = Vec::new();
    let mut verts: Vec<VertexKey> = all.iter().flat_map(|(_, l)| [l.start(), l.end()]).collect();
    verts.sort_unstable();
    verts.dedup();
    let ends_all = verts.clone();
    for v in verts {
        let fan = body
            .edges_of_vertex(v)
            .ok_or_else(|| unwalked(EntityId::Vertex(v), "a chain vertex's edge fan"))?;
        if !fan.iter().all(|e| requested.binary_search(e).is_ok()) {
            continue;
        }
        if let Some((r, ends)) = corner_reach(body, v, &at(v), (mixed, rounds), (ball, kind), band)?
        {
            reaches.push(r);
            corners.push((v, ends));
        }
    }
    let cut = mixed_cuts(turns, &all)?;
    let met: Vec<VertexKey> = turns
        .iter()
        .filter(|t| t.meet.seam.is_some())
        .map(|t| t.vertex)
        .chain(rounds.iter().map(|c| c.vertex))
        .collect();
    let supports: Vec<Vec<FaceKey>> = chains
        .iter()
        .map(|c| c.links().flat_map(|l| [l.face_a, l.face_b]).collect())
        .collect();
    let mut walls = Vec::new();
    for t in turns {
        let &[a, b] = &at(t.vertex)[..] else {
            return Err(disagrees(
                EntityId::Vertex(t.vertex),
                "a turn's vertex does not end two links",
            ));
        };
        // A mixed turn's near band is cut off in the far one's strip plane
        // ([`MixedCut`]), and runs on past nothing.
        if a.1.convexity != b.1.convexity {
            continue;
        }
        if points_out(body, t, a.1.convexity)? {
            walls.extend(walls_near(body, t, [a.1, b.1])?);
        } else {
            reaches.extend(turn_reach(body, t, [a, b])?);
        }
    }
    // At a corner patch the two rims' walls bound their bands as at a turn;
    // what goes past the bands' ends there is the patch's ([`corner_reach`]).
    for c in rounds {
        let here = at(c.vertex);
        let [e, f] = c.turn.meet.trihedron.edges;
        let of = |e: EdgeKey| here.iter().map(|(_, l)| *l).find(|l| l.edge() == e);
        let (Some(a), Some(b)) = (of(e), of(f)) else {
            return Err(disagrees(
                EntityId::Vertex(c.vertex),
                "a round corner's vertex does not end its two rims",
            ));
        };
        if points_out(body, &c.turn, a.convexity)? {
            walls.extend(walls_near(body, &c.turn, [a, b])?);
        }
    }
    let sections = section_vertices(body, chains)?;
    for (ci, link) in &all {
        let (carrier, t0, t1) = carrier_of(body, link.edge())?;
        let st = station(*link, carrier.eval(geom::mid_param(t0, t1)))?;
        let pieces = if link.arm.is_coaxial() {
            // An open chain's link and a mixed rim's arc between two
            // sections go round their own arcs; a rim on one support pair
            // is one band over the whole turn.
            let arc = match chains[*ci].closure {
                ChainClosure::Open { head, tail } => ArcWindow {
                    windowed: true,
                    cut: &[head, tail],
                    corners: &met,
                    walls: &walls,
                },
                ChainClosure::Closed => ArcWindow {
                    windowed: sections.contains(&link.start()) && sections.contains(&link.end()),
                    cut: &[],
                    corners: &[],
                    walls: &[],
                },
            };
            circular_reach(body, link, &st, (&ends_all, arc), *ci, band)?
        } else {
            let ends_at = [link.start(), link.end()].map(|v| WindowEnd::Vertex {
                v,
                edge: link.edge(),
            });
            vec![straight_reach(
                body,
                *link,
                ends_at,
                &st,
                &corners,
                (&ends_all, taken, &sections, &cut, turns, &walls),
                *ci,
                band,
            )?]
        };
        for mut r in pieces {
            r.skip.extend(&supports[*ci]);
            r.skip.sort_unstable();
            r.skip.dedup();
            reaches.push(r);
        }
    }
    // A contact's crescents read as one chain apart from every edge's: the
    // supports of both are skipped by each, and the two meet at no vertex
    // but share the touch line, so neither meters the other's band.
    for (k, pair) in contacts.iter().enumerate() {
        let ci = chains.len() + k;
        let supports: Vec<FaceKey> = pair.iter().flat_map(|l| [l.face_a, l.face_b]).collect();
        for link in pair {
            let [e0, e1] = link.site.ends;
            let st = station(link, e0.point.mid(e1.point))?;
            let ends_at = [e0, e1].map(|e| WindowEnd::Contact {
                point: e.point,
                caps: e.caps,
            });
            let mut r = straight_reach(
                body,
                link,
                ends_at,
                &st,
                &corners,
                (&ends_all, taken, &sections, &cut, turns, &walls),
                ci,
                band,
            )?;
            r.skip.extend(&supports);
            r.skip.sort_unstable();
            r.skip.dedup();
            reaches.push(r);
        }
    }
    Ok(reaches)
}

/// **Meter every chain's reach against every face of its piece that it does
/// not exclude, and what it adds against the body's other pieces** (module
/// docs), before any mutation, completing the
/// request's three-way verdict `unclear` (the end-face meter's readings
/// so far). With what the request consumes goes back what its bands do to
/// the other pieces ([`Neighbour`]).
///
/// # Errors
///
/// [`BlendError::FaceClearance`] for a face crossing a reach, or not
/// certified clear of one; [`BlendError::ReachSpent`] where a reading that
/// may have certified it ran out of work; [`BlendError::WhollyInside`] when
/// every face and cycle read not clear lies wholly inside ([`Unclear`]);
/// [`BlendError::Escalated`] for an in-band margin;
/// [`BlendError::BodyNotIntact`] for a body the meter cannot read.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
pub(crate) fn band_reach<T: geom_brep::ScalarLanes + topo::AtRestPolicy + Bounds>(
    body: &Body<T>,
    (chains, contacts, mixed, turns, rounds): Request<'_, T>,
    ball: Size<T>,
    kind: BlendKind,
    (band, tol): (Band, Tol),
    unclear: Unclear<T>,
) -> Result<Reached, BlendError> {
    let taken: Vec<LoopKey> = unclear
        .taken()
        .iter()
        .filter(|(r, _)| r.on == RingOn::Strip)
        .map(|(r, _)| r.ring)
        .collect();
    let reaches = reaches(
        body,
        (chains, contacts, mixed, turns, rounds),
        &taken,
        (ball, kind),
        band,
    )?;
    let boxes = FaceBoxes::of(body, band);
    let request = (chains, contacts);
    T::on_value(CellReadings {
        body,
        request,
        reaches,
        boxes,
        unclear,
        band,
        tol,
    })
}

/// **What is left once the reaches are built**: reading them over cells,
/// which ends in selections (clear, crossing or inside, and which cycles
/// and faces are consumed). So it runs on the value channel, where a
/// cell's corners are places ([`box_corner`]). What the bands do to the
/// other pieces of the body is read with it, whole ([`Reached`]).
struct CellReadings<'a, T: Real> {
    body: &'a Body<T>,
    request: (&'a [Chain<T>], &'a [[ContactLink<T>; 2]]),
    reaches: Vec<Stretch<T>>,
    boxes: FaceBoxes,
    unclear: Unclear<T>,
    band: Band,
    tol: Tol,
}

impl<T: geom_brep::ScalarLanes + topo::AtRestPolicy> geom_core::BracketHalf<T::Value>
    for CellReadings<'_, T>
{
    type Out = Result<Reached, BlendError>;

    fn run(self) -> Self::Out
    where
        T::Value: Bounds,
    {
        read_cells(self)
    }
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question, on the value channel of `band_reach`'s scalar
fn read_cells<T: geom_brep::ScalarLanes + topo::AtRestPolicy>(
    cells: CellReadings<'_, T>,
) -> Result<Reached, BlendError>
where
    T::Value: Bounds,
{
    let CellReadings {
        body,
        request: (chains, contacts),
        reaches,
        boxes,
        unclear,
        band,
        tol,
    } = cells;
    // A face's cover is read off the body, so its sheet axis stays the
    // body's.
    let sheets: Vec<Option<geom::Line<T>>> = reaches.iter().map(|r| r.sheet).collect();
    let reaches: Vec<Stretch<T::Value>> = reaches.iter().map(Stretch::projected).collect();
    let mut unclear = unclear.projected();
    // Two chains that share a vertex meet there in a corner or a turn,
    // which the corner predicate and the surgery judge: their bands
    // touch by construction.
    // A chain index past the request's chains is a contact's
    // (`contacts`, above), whose links end at no vertex.
    let convexity_of = |ci: usize| match chains.get(ci) {
        Some(chain) => chain.first().convexity,
        None => contacts[ci - chains.len()][0].convexity,
    };
    let meet_of = |ci: usize| match chains.get(ci) {
        Some(chain) => chain.first().meet(),
        None => contacts[ci - chains.len()][0].meet(),
    };
    let ends: Vec<Vec<VertexKey>> = chains
        .iter()
        .map(|c| c.links().flat_map(|l| [l.start(), l.end()]).collect())
        .chain(contacts.iter().map(|_| Vec::new()))
        .collect();
    let meet = |a: usize, b: usize| ends[a].iter().any(|v| ends[b].contains(v));
    let pieces = Pieces::left_by(body, (chains, contacts));
    let adds = |r: &Stretch<T::Value>| {
        r.chains
            .iter()
            .any(|&x| convexity_of(x) == Convexity::Concave)
    };
    let band_of = |r: &Stretch<T::Value>| match r.spine {
        Some((edge, _)) => Meet::Edge(edge),
        None => meet_of(r.chain),
    };
    let request = AmongPieces {
        pieces: &pieces,
        reaches: &reaches,
    };
    let mut neighbours = Neighbours::default();
    for (at_reach, (reach, &sheet)) in reaches.iter().zip(&sheets).enumerate() {
        if unclear.settled() {
            break;
        }
        let rlo = reach.lo.to_array().map(certified_lo);
        let rhi = reach.hi.to_array().map(certified_hi);
        // A box clipped to the reach's: what of it lies in the reach lies
        // in both. A poison box reads as the reach's own.
        let clipped = |(flo, fhi): ([f64; 3], [f64; 3])| {
            let clip = |f: f64, r: f64, keep: fn(f64, f64) -> f64| {
                if f.is_nan() { r } else { keep(f, r) }
            };
            let lo: [f64; 3] = core::array::from_fn(|k| clip(flo[k], rlo[k], f64::max));
            let hi: [f64; 3] = core::array::from_fn(|k| clip(fhi[k], rhi[k], f64::min));
            (lo, hi)
        };
        for (at_face, face, fbox) in boxes.meeting(STRIP_FACES, rlo, rhi) {
            if unclear.settled() {
                break;
            }
            if reach.skip.binary_search(&face).is_ok()
                || reach.sides.contains(&surface_key(body, face)?)
            {
                continue;
            }
            let bounds = clipped(fbox);
            let own = pieces.own(reach.chain);
            let other = body.solid_of_face(face).filter(|&s| pieces.of(s) != own);
            if let Some(solid) = other {
                // A band that takes material off its own piece changes no
                // other.
                if adds(reach) {
                    try_candidate(STRIP_FACES, [at_reach, at_face], || {
                        let read = face_beside(
                            body,
                            (solid, face, bounds),
                            (reach, sheet),
                            request,
                            (band, tol),
                        )?;
                        if let Some(overlaps) = read {
                            neighbours.note(
                                &pieces,
                                reach.chain,
                                Neighbour {
                                    band: band_of(reach),
                                    solid,
                                    face,
                                    overlaps,
                                },
                            );
                        }
                        let read = match read {
                            None => CandidateRead::Clear,
                            Some(true) => CandidateRead::Stands,
                            Some(false) => CandidateRead::Unread,
                        };
                        Ok::<_, BlendError>((read, ()))
                    })?;
                }
                continue;
            }
            try_candidate(STRIP_FACES, [at_reach, at_face], || {
                strip_face(
                    body,
                    (face, fbox, bounds),
                    sheet,
                    (reach, request),
                    &convexity_of,
                    &mut unclear,
                    band,
                )
                .map(|read| (read, ()))
            })?;
        }
        // The bands of the request's other chains: each mints its blend
        // surface over its own reach, a face this reach must clear too —
        // except a concave band's surface inside a convex band's reach.
        // There the convex band removes material the concave one's region
        // already overlapped: the concave surface is the boundary of what
        // it adds, and what the convex band leaves is metered against the
        // concave reach (its faces' surviving parts above, its own band
        // surface here, the other way round).
        let removes = convexity_of(reach.chain) == Convexity::Convex;
        let apart = |r: &Stretch<T::Value>| {
            r.chains
                .iter()
                .all(|x| reach.chains.iter().all(|y| x != y && !meet(*x, *y)))
        };
        mark_search(STRIP_BANDS);
        for (at_other, other) in reaches
            .iter()
            .enumerate()
            .filter(|(_, r)| apart(r) && !(removes && convexity_of(r.chain) == Convexity::Concave))
        {
            if unclear.settled() {
                break;
            }
            let olo = other.lo.to_array().map(certified_lo);
            let ohi = other.hi.to_array().map(certified_hi);
            if (0..3).any(|k| ohi[k] < rlo[k] || rhi[k] < olo[k]) {
                continue;
            }
            let banded = |role: &Role| *role != Role::Band;
            let confining: Vec<&Bound<T::Value>> = match &other.confine {
                Some(c) => c.iter().collect(),
                None => other
                    .bounds
                    .iter()
                    .filter(|(role, _)| banded(role))
                    .map(|(_, b)| b)
                    .collect(),
            };
            let off_patch = |cell: &Cell<T::Value>| {
                confining
                    .iter()
                    .map(|b| b.low(cell))
                    .reduce(|m, g| m.max(g))
            };
            let off_patch_in_sheet = |rect: Rect<T::Value>| {
                if !same_sheet(other, reach) {
                    return None;
                }
                confining
                    .iter()
                    .map(|b| b.low_in_sheet(rect))
                    .collect::<Option<Vec<T::Value>>>()?
                    .into_iter()
                    .reduce(|m, g| m.max(g))
            };
            let mut examine = || -> Result<CandidateRead, BlendError> {
                let clear = metered(
                    &|| None,
                    reach,
                    &other.surface,
                    clipped((olo, ohi)),
                    &off_patch,
                    &off_patch_in_sheet,
                    band,
                );
                // On another piece it refuses nothing: where this band adds
                // material, whether the two bands' materials meet is not
                // decided.
                if pieces.own(other.chain) != pieces.own(reach.chain) {
                    let margin = Margin::of(clear.bound);
                    let decision = BlendDecision::FaceClearance;
                    let read = classify(BlendSite::Chain, decision, margin, band);
                    if !adds(reach) || matches!(read, Ok(Sign::Positive)) {
                        return Ok(CandidateRead::Clear);
                    }
                    let (solid, face) = pieces.support(other.chain);
                    neighbours.note(
                        &pieces,
                        reach.chain,
                        Neighbour {
                            band: band_of(reach),
                            solid,
                            face,
                            overlaps: false,
                        },
                    );
                    return Ok(CandidateRead::Unread);
                }
                // The other band has no face yet: name its chain.
                let (at, chain) = (meet_of(other.chain).entity(), convexity_of(reach.chain));
                let bound = clear.bound;
                // question-mark: not-a-search — every band must read clear, and the loop ends
                // early only on a request already refused.
                let (sign, open) = clearance_sign(clear, at, chain, band)?;
                if sign == Sign::Positive {
                    return Ok(CandidateRead::Clear);
                }
                let out = unclear.told(open);
                unclear.bound(bound, uncertified(bound, sign, out, (at, chain), band));
                Ok(CandidateRead::Unread)
            };
            try_candidate(STRIP_BANDS, [at_reach, at_other], || {
                examine().map(|read| (read, ()))
            })?;
        }
    }
    for (ci, meet, at) in added_points(body, (chains, contacts))? {
        // A piece that holds the point has a face on every ray from it.
        let place = at.map(Real::without_tangent);
        let from = [place.x, place.y, place.z].map(certified_lo);
        let to = [f64::INFINITY, certified_hi(place.y), certified_hi(place.z)];
        for (_, face, _) in boxes.meeting(HOLDING_FACES, from, to) {
            let Some(solid) = body.solid_of_face(face) else {
                continue;
            };
            if pieces.of(solid) == pieces.own(ci) || neighbours.hold(&pieces, ci, solid) {
                continue;
            }
            let here = (
                from,
                [
                    certified_hi(place.x),
                    certified_hi(place.y),
                    certified_hi(place.z),
                ],
            );
            let overlaps = match topo::point_in_solid_of(body, solid, at, band, tol) {
                Ok(topo::SolidContainment::Out) => continue,
                Ok(topo::SolidContainment::In) => request.leaves(solid, &here),
                // A face of the solid through the place was read above; what is
                // left is a containment that did not read.
                Ok(topo::SolidContainment::OnBoundary) | Err(_) => false,
            };
            neighbours.note(
                &pieces,
                ci,
                Neighbour {
                    band: meet,
                    solid,
                    face,
                    overlaps,
                },
            );
        }
    }
    Ok(Reached {
        consumed: unclear.verdict()?,
        neighbours: neighbours.0.into_values().collect(),
    })
}

/// The regions of `face` that the request's chains but `reach`'s own replace
/// ([`Stretch::replaces`]). A support of another chain is replaced between
/// that chain's edge and its trimline by that chain's band, whose own surface
/// is metered apart: what survives is the face outside that band's reach, so a
/// cell that lies in it whole is clear.
fn replaced_by_others<'a, T: Real>(
    reach: &Stretch<T>,
    reaches: &'a [Stretch<T>],
    face: FaceKey,
) -> Vec<&'a [Bound<T>]> {
    reaches
        .iter()
        .filter(|r| r.chains.iter().all(|c| !reach.chains.contains(c)))
        .flat_map(|r| r.replaces.iter())
        .filter(|(f, _)| *f == face)
        .map(|(_, b)| b.as_slice())
        .collect()
}

/// How surely `cell` lies in one of `others` whole ([`replaced_by_others`]).
fn off_replaced<T: Real>(others: &[&[Bound<T>]], cell: &Cell<T>) -> Option<T> {
    others
        .iter()
        .filter_map(|b| b.iter().map(|b| b.high(cell)).reduce(|m, g| m.max(g)))
        .map(|h| -h)
        .reduce(|m, g| m.max(g))
}

/// [`off_replaced`], of a rectangle of `reach`'s sheet.
// sole-bounds: selection — `same_frame` over two reaches' frames; the same disposition
fn off_replaced_in_sheet<T: Bounds>(
    others: &[&[Bound<T>]],
    reach: &Stretch<T>,
    rect: Rect<T>,
) -> Option<T> {
    reach.sheet?;
    others
        .iter()
        .filter_map(|b| {
            b.iter()
                .map(|b| {
                    let mine = same_frame(b.frame()?, reach.sheet?);
                    if mine { b.high_in_sheet(rect) } else { None }
                })
                .collect::<Option<Vec<T>>>()?
                .into_iter()
                .reduce(|m, g| m.max(g))
        })
        .map(|h| -h)
        .reduce(|m, g| m.max(g))
}

/// **What touched the strip of a support that the concave band of `crease`
/// covers is in the material the band adds**: `touch` is such a touch, and the
/// other solid of it overlaps the band's for certain, noted in `neighbours`.
/// A touch of one solid with itself says nothing here.
pub(crate) fn covered<T: Real>(
    body: &Body<T>,
    crease: EdgeKey,
    touch: topo::Contact,
    neighbours: &mut Vec<Neighbour>,
) {
    let solid_of = |cell| topo::census_cell_solid(body, cell);
    let own = solid_of(topo::Cell::Edge(crease));
    let other = |cell: &topo::Cell| solid_of(*cell).filter(|s| Some(*s) != own);
    let cells = touch.cells();
    let Some((cell, solid)) = cells.iter().find_map(|c| Some((*c, other(c)?))) else {
        return;
    };
    let face = match cell {
        topo::Cell::Face(face) => Some(face),
        topo::Cell::Edge(edge) => Some(topo::edge_faces(body, edge)[0]),
        topo::Cell::Vertex(vertex) => body
            .faces_of_vertex(vertex)
            .and_then(|faces| faces.first().copied()),
    };
    let Some(face) = face else { return };
    let sure = Neighbour {
        band: Meet::Edge(crease),
        solid,
        face,
        overlaps: true,
    };
    keep(body, sure, neighbours);
}

/// `more` kept among `neighbours`, one for each pair of solids: an overlap in
/// place of a reading that was not decided.
pub(crate) fn keep<T: Real>(body: &Body<T>, more: Neighbour, neighbours: &mut Vec<Neighbour>) {
    let own = |n: &Neighbour| match n.band {
        Meet::Edge(e) => topo::census_cell_solid(body, topo::Cell::Edge(e)),
        Meet::Contact(_) => None,
    };
    let of = own(&more);
    let held = neighbours
        .iter_mut()
        .find(|n| n.solid == more.solid && of.is_some() && own(n) == of);
    match held {
        Some(held) if held.overlaps || !more.overlaps => {}
        Some(held) => *held = more,
        None => neighbours.push(more),
    }
}

/// **What a face of another piece does to a reach that adds material**:
/// `None` where what the request leaves of it is certified clear of the
/// reach or touches it at most, `Some(true)` where a point of its solid is
/// certainly in the material, and `Some(false)` where neither reads. A flat
/// face is read exactly ([`beside`]), and any by its cells.
///
/// # Errors
///
/// [`beside`]'s.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn face_beside<T: geom_brep::ScalarLanes + topo::AtRestPolicy>(
    body: &Body<T>,
    (solid, face, bounds): (SolidKey, FaceKey, Corners),
    (reach, sheet): (&Stretch<T::Value>, Option<geom::Line<T>>),
    request: AmongPieces<'_, T::Value>,
    (band, tol): (Band, Tol),
) -> Result<Option<bool>, BlendError>
where
    T::Value: Bounds,
{
    if beside::no_deeper(body, (solid, face), reach, (band, tol))? {
        return Ok(None);
    }
    if beside::point_within(body, (solid, face), reach, request, (band, tol))? {
        return Ok(Some(true));
    }
    let surface = surface_of(body, face)?.projected();
    let others = replaced_by_others(reach, request.reaches, face);
    let off = |cell: &Cell<T::Value>| off_replaced(&others, cell);
    let off_in_sheet = |rect: Rect<T::Value>| off_replaced_in_sheet(&others, reach, rect);
    let image = || sheet_clip(body, face, sheet?, band).map(|clip| clip.map(Real::without_tangent));
    let clear = metered(&image, reach, &surface, bounds, &off, &off_in_sheet, band);
    let margin = Margin::of(clear.bound);
    let read = classify(BlendSite::Chain, BlendDecision::FaceClearance, margin, band);
    Ok(if matches!(read, Ok(Sign::Positive)) {
        None
    } else {
        Some(false)
    })
}

/// **One face against one chain's reach** ([`read_cells`]): clear where its
/// bound reads definitely positive, and standing where the face is read
/// wholly inside the reach. One that is neither is unread, since a bound that
/// does not clear a face says nothing of where it lies, and leaves that bound
/// in `unclear`. The face comes with its box, and with that box clipped to the
/// reach's.
///
/// # Errors
///
/// As [`read_cells`], of this face.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question; the body of its loop
fn strip_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (face, fbox, bounds): (FaceKey, Corners, Corners),
    sheet: Option<geom::Line<T>>,
    (reach, request): (&Stretch<T::Value>, AmongPieces<'_, T::Value>),
    convexity_of: &dyn Fn(usize) -> Convexity,
    unclear: &mut Unclear<T::Value>,
    band: Band,
) -> Result<CandidateRead, BlendError>
where
    T::Value: Bounds,
{
    let decision = BlendDecision::FaceClearance;
    let classify_bound =
        |bound: T::Value| classify(BlendSite::Chain, decision, Margin::of(bound), band);
    let surface = surface_of(body, face)?.projected();
    let others = replaced_by_others(reach, request.reaches, face);
    let replaced = |cell: &Cell<T::Value>| off_replaced(&others, cell);
    let replaced_in_sheet = |rect: Rect<T::Value>| off_replaced_in_sheet(&others, reach, rect);
    let clear = metered(
        &|| sheet_clip(body, face, sheet?, band).map(|clip| clip.map(Real::without_tangent)),
        reach,
        &surface,
        bounds,
        &replaced,
        &replaced_in_sheet,
        band,
    );
    let bound = clear.bound;
    let (sign, open) =
        clearance_sign(clear, EntityId::Face(face), convexity_of(reach.chain), band)?;
    if sign == Sign::Positive {
        return Ok(CandidateRead::Clear);
    }
    // What left each of the readings open that may still certify
    // the face.
    let mut open = vec![open];
    // Not clear: read against each reach on its own piece whose bounds are
    // its band's material exactly, unless the face is a chain's support (whose
    // boundary the request may itself be carving away) or one that
    // reach skips. CROSSING, a measurement, where a point of the
    // face's boundary is certainly in that material and another
    // certainly out of it; WHOLLY INSIDE where every point of the
    // face is certainly in it; otherwise a bound.
    let supports_a_band = request
        .reaches
        .iter()
        .any(|r| r.replaces.iter().any(|(f, _)| *f == face));
    let exacts: Vec<&Stretch<T::Value>> = if supports_a_band {
        Vec::new()
    } else {
        request
            .reaches
            .iter()
            .filter(|r| request.pieces.own(r.chain) == request.pieces.own(reach.chain))
            .filter(|r| !r.core.is_empty() && r.skip.binary_search(&face).is_err())
            .collect()
    };
    for exact in &exacts {
        let Some((depth, out)) = boundary_reading(body, face, &exact.core)? else {
            continue;
        };
        if classify_bound(depth)? == Sign::Negative && sure(BOUNDARY_OUT, out, band) {
            return Err(BlendError::FaceClearance {
                at: EntityId::Face(face),
                chain: convexity_of(exact.chain),
                margin: classified(decision, depth, band, Sign::Negative),
                bounded: false,
            });
        }
    }
    let inside = exacts.iter().find_map(|exact| {
        let cells = Allowed::fixed(CELL_BUDGET);
        match inside_bound(Cell::new, &exact.core, &surface, fbox, cells, band) {
            Ok(deep) => Some((exact, deep)),
            Err(cap) => {
                open.push(cap);
                None
            }
        }
    });
    if let Some((exact, deep)) = inside {
        let sign = classify_bound(deep)?;
        let refusal = BlendError::WhollyInside {
            at: EntityId::Face(face),
            chain: convexity_of(exact.chain),
            margin: classified(decision, deep, band, sign),
        };
        // A straight band's exact core lies in its prism.
        match exact.spine {
            Some((crease, _)) => unclear.prism_face(face, crease, deep, refusal),
            None => unclear.unconsumed_inside(deep, refusal),
        }
        return Ok(CandidateRead::Stands);
    }
    // Inside the prism a straight band removes or fills, read through
    // the cycles its caps' meter read inside the sliver, or through
    // those the strip meter read inside one support's strip.
    if let Some((edge, tau)) = reach.spine.filter(|_| !supports_a_band) {
        let mine = |on: &dyn Fn(RingOn) -> bool| -> Vec<(TakenRing, T::Value)> {
            unclear
                .taken()
                .iter()
                .filter(|(r, _)| r.crease == edge && on(r.on))
                .copied()
                .collect()
        };
        let caps = mine(&|on| matches!(on, RingOn::Cap { .. }));
        // The prism's slice in a cap's plane is an affine image
        // of `S⊥` (projection along `τ`), so `S⊥` is convex
        // exactly when that slice is; a ring read through the
        // exact triangle certifies it for its cap.
        let convex = caps
            .iter()
            .all(|(r, _)| r.on == RingOn::Cap { convex: true });
        let depth_in = |core: &[Bound<T::Value>], c: &Curve3<T::Value>, span| {
            let speed = geom::carrier_speed::speed_sup(c).get();
            let pieces = Allowed::fixed(EDGE_PIECES);
            curve_in_core(Cell::new, speed, &|t| c.eval(t), span, core, pieces, band)
        };
        let in_core = |c: &Curve3<T::Value>, span| depth_in(&reach.core, c, span);
        let by_boundary = match &surface {
            Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                sure(PLANE_OFF_TANGENT, normal.normalize().dot(tau).abs(), band)
            }
            _ => false,
        };
        let mut readings = vec![inside_or_stop(prism_inside(
            body,
            face,
            &surface,
            fbox,
            &Prism {
                tau,
                rings: &caps,
                convex,
                in_core: &in_core,
                strip: None,
            },
            by_boundary,
        ))?];
        for strip in &reach.strips {
            let rings = mine(&|on| on == RingOn::Strip);
            let rings: Vec<_> = rings
                .into_iter()
                .filter(|(r, _)| r.face == strip.support)
                .collect();
            let in_beside = |c: &Curve3<T::Value>, span| depth_in(&strip.bounds, c, span);
            let (lo, hi) = (box_corner(fbox.0), box_corner(fbox.1));
            let nu = strip
                .along
                .as_ref()
                .filter(|h| {
                    sure(
                        STRIP_CORNER,
                        T::Value::zero() - corner_max(lo, hi, |x| h.at(x)),
                        band,
                    )
                })
                .map(|_| strip.normal);
            readings.push(inside_or_stop(prism_inside(
                body,
                face,
                &surface,
                fbox,
                &Prism {
                    tau,
                    rings: &rings,
                    convex: strip.convex,
                    in_core: &in_core,
                    strip: Some((&in_beside, nu)),
                },
                by_boundary,
            ))?);
        }
        let deepest = readings
            .into_iter()
            .filter_map(|reading| match reading {
                Ok(depth) if sure(DEEPEST, depth.deep, band) => Some(depth.deep),
                Ok(depth) => {
                    open.push(Box::new(move || depth.ran_out(band)));
                    None
                }
                Err(stop) => {
                    open.push(Box::new(move || stop.ran_out()));
                    None
                }
            })
            .reduce(|m, x| {
                if certified_hi(x) > certified_hi(m) {
                    x
                } else {
                    m
                }
            });
        if let Some(excess) = deepest {
            let deep = T::Value::zero() - excess;
            let sign = classify_bound(deep)?;
            unclear.prism_face(
                face,
                edge,
                deep,
                BlendError::WhollyInside {
                    at: EntityId::Face(face),
                    chain: convexity_of(reach.chain),
                    margin: classified(decision, deep, band, sign),
                },
            );
            return Ok(CandidateRead::Stands);
        }
    }
    let out = unclear.told(|| open.into_iter().find_map(|open| open()));
    let chain = convexity_of(reach.chain);
    unclear.bound(
        bound,
        uncertified(bound, sign, out, (EntityId::Face(face), chain), band),
    );
    Ok(CandidateRead::Unread)
}

/// **A clearance's sign**, its refusal in band told by how the walk
/// ended: a bound that ran out of work is where the work stopped, and no
/// margin of the face's, so it is no escalation of one. With the sign goes
/// back what left the clearance open, for a refusal past the band.
///
/// # Errors
///
/// [`BlendError::Escalated`] in band, and [`BlendError::ReachSpent`]
/// there where a cap left the clearance open.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
fn clearance_sign<'a, T: Decide + Bounds>(
    clear: Cleared<'a, T>,
    at: EntityId,
    chain: Convexity,
    band: Band,
) -> Result<(Sign, Open<'a>), BlendError> {
    let margin = Margin::of(clear.bound);
    match classify(BlendSite::Chain, BlendDecision::FaceClearance, margin, band) {
        Ok(sign) => Ok((sign, clear.open)),
        Err(escalated @ BlendError::Escalated { .. }) => Err(match (clear.open)() {
            Some(out) => BlendError::ReachSpent {
                at,
                chain,
                reached: measured(clear.bound),
                out,
            },
            None => escalated,
        }),
        Err(other) => Err(other),
    }
}

/// The refusal of a face or band certified nothing, its clearance bound
/// read as `sign`: the floor's, or the cap's where one is still `open`.
// sole-bounds: payload — carries a classified bound into the refusal that reports it, by `classified`
// or `measured`; which of the two is chosen by the cap, and nothing is read off the bound
fn uncertified<T: Bounds>(
    bound: T,
    sign: Sign,
    open: Option<RanOut>,
    (at, chain): (EntityId, Convexity),
    band: Band,
) -> BlendError {
    match open {
        Some(out) => BlendError::ReachSpent {
            at,
            chain,
            reached: measured(bound),
            out,
        },
        None => BlendError::FaceClearance {
            at,
            chain,
            margin: classified(BlendDecision::FaceClearance, bound, band, sign),
            bounded: true,
        },
    }
}

/// Whether two reaches are read in one and the same meridian sheet, so
/// that the bounds of one are functions of the other's sheet.
// sole-bounds: selection — `same_frame` over two reaches' frames; the same disposition
fn same_sheet<T: Bounds>(a: &Stretch<T>, b: &Stretch<T>) -> bool {
    matches!((a.sheet, b.sheet), (Some(x), Some(y)) if same_frame(x, y))
}

/// Whether two sheet frames are one frame, each coordinate one real at
/// every member ([`Real::same_number`]), so that one band's sheet bounds
/// may be read on the other's sheet rectangles.
///
/// A yes to two frames that part at some member would state a bound that
/// member breaks, so it has to be one datum and not two alike; at
/// `Interval` that question's own gap is this reader's. A frame with no
/// reading is none, itself included: two refusals are one answer to that
/// question, and a sheet bound does not read the axis, so it would not
/// refuse with it. A no only drops a clearing term, and the cell is read in
/// space.
// sole-bounds: selection — whether each coordinate of two sheet frames has ends at all, no end
// compared; a no only drops a clearing term, so it moves cost, never what a margin encloses
fn same_frame<T: Bounds>(x: geom::Line<T>, y: geom::Line<T>) -> bool {
    let data = |geom::Line { origin: o, dir: a }: geom::Line<T>| {
        [o.x, o.y, o.z, a.get().x, a.get().y, a.get().z]
    };
    data(x)
        .into_iter()
        .zip(data(y))
        .all(|(a, b)| a.ends().is_some() && a.same_number(b))
}

/// Two readings of one clearance, either of which certifies it: the better
/// bound, left open by a cap where either was.
fn either<'a, T: Real>(a: Cleared<'a, T>, b: Cleared<'a, T>) -> Cleared<'a, T> {
    Cleared {
        bound: a.bound.max(b.bound),
        open: Box::new(|| (a.open)().or_else(b.open)),
    }
}

/// **One surface against one reach**, in the meridian sheet and in
/// space, each a lower bound. A surface whose sheet slack is below the
/// reach's width is near coaxial, so the sheet is read first; any other
/// is read in space first, where it clears in a few cells while the
/// sheet, its slack wider than the band, would spend the whole budget.
/// The second path runs only where the first does not certify. `extra`
/// and `extra_in_sheet` are further clearing reads (a lower bound that,
/// positive, says the cell holds no point to meter), and `image` the
/// face's own in the reach's sheet ([`sheet_clip`]), `None` where it has
/// none.
///
/// Either path clears the face alone, so the clearance is left open by a
/// cap where either was: one at its floor says nothing of the other.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[allow(clippy::too_many_arguments)]
fn metered<'a, T: Decide<Value = T> + Bounds>(
    image: &dyn Fn() -> Option<Rect<T>>,
    reach: &'a Stretch<T>,
    surface: &'a Surface<T>,
    bounds: Corners,
    extra: &'a dyn Fn(&Cell<T>) -> Option<T>,
    extra_in_sheet: &'a dyn Fn(Rect<T>) -> Option<T>,
    band: Band,
) -> Cleared<'a, T> {
    let sheet = || face_bound_in_sheet(image, reach, surface, bounds, extra_in_sheet, band);
    let space = || face_bound(reach, surface, bounds, extra, band);
    let certified = |m: &Cleared<T>| sure(METERED, m.bound, band);
    let coaxial = reach
        .sheet
        .and_then(|axis| sheet_fn(surface, axis, (reach.lo, reach.hi)))
        .is_some_and(|(_, slack)| certified_hi(slack) < certified_lo(reach.width));
    if coaxial {
        match sheet() {
            Some(m) if certified(&m) => m,
            Some(m) => either(m, space()),
            None => space(),
        }
    } else {
        let m = space();
        if certified(&m) {
            return m;
        }
        match sheet() {
            Some(s) => either(m, s),
            None => m,
        }
    }
}

/// Where a point stands to a request's reaches ([`reach_depths_for_tests`]):
/// each the least over them, negative inside.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Debug)]
pub struct ReachDepth {
    /// How far outside every region, or outside its box, the point is.
    pub region: f64,
    /// How far outside every region read as a band's exact material;
    /// infinite where the request has none.
    pub core: f64,
    /// Per support, how far outside every region of it read as replaced
    /// by a band; of a point on the support alone.
    pub replaced: std::collections::BTreeMap<FaceKey, f64>,
}

/// The test-support door to the regions themselves: the battery's verdict
/// on the request, its reaches, and where each of `points` stands to them,
/// so a row can ask whether what a blend changes lies in them. No ring is
/// taken off a strip. Compiled into no shipped build.
///
/// # Errors
///
/// The battery's, and whatever building a reach refuses.
#[cfg(any(test, feature = "test-support"))]
pub fn reach_depths_for_tests(
    body: &Body<f64>,
    edges: &[EdgeKey],
    (kind, size): (BlendKind, f64),
    points: &[Point3<f64>],
    tol: geom_core::Tol,
) -> Result<Vec<ReachDepth>, BlendError> {
    let band = Band::linear(tol)?;
    let req = super::BlendRequest {
        body,
        records: &topo::ContactRecords::default(),
        meets: Meet::edges(edges.to_vec()),
        size: Size::fixture(size),
    };
    let v = super::battery::run_battery_for(&req, band, kind)?;
    let request = (
        &v.chains[..],
        &v.contacts[..],
        &v.mixed[..],
        &v.turns[..],
        &v.round_corners[..],
    );
    let all = reaches(req.body, request, &[], (req.size, kind), band)?;
    let least = |per: &dyn Fn(&Stretch<f64>) -> Option<f64>| {
        all.iter().filter_map(per).fold(f64::INFINITY, f64::min)
    };
    Ok(points
        .iter()
        .map(|&x| ReachDepth {
            region: least(&|r| {
                let (lo, hi, q) = (r.lo.to_array(), r.hi.to_array(), x.to_array());
                let outside = (0..3).map(|k| (lo[k] - q[k]).max(q[k] - hi[k]));
                let bounds = r.bounds.iter().map(|(_, b)| b.at(x));
                outside.chain(bounds).reduce(f64::max)
            }),
            core: least(&|r| r.core.iter().map(|b| b.at(x)).reduce(f64::max)),
            replaced: all.iter().flat_map(|r| &r.replaces).fold(
                std::collections::BTreeMap::new(),
                |mut per, (f, region)| {
                    let depth = region
                        .iter()
                        .map(|b| b.at(x))
                        .fold(f64::NEG_INFINITY, f64::max);
                    let least = per.entry(*f).or_insert(f64::INFINITY);
                    *least = depth.min(*least);
                    per
                },
            ),
        })
        .collect())
}

/// What the bands of a fillet request add to the other solids of its body,
/// read by [`band_reach_for_tests`]'s walk: each solid that is not certified
/// clear of them, and whether it certainly overlaps them.
///
/// # Errors
///
/// As [`band_reach_for_tests`].
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[cfg(any(test, feature = "test-support"))]
pub fn band_neighbours_for_tests<T: topo::AtRestPolicy + Bounds>(
    req: &super::BlendRequest<'_, T>,
    decide: (Band, Tol),
) -> Result<Vec<(SolidKey, bool)>, BlendError> {
    Ok(reached_for_tests(req, decide)?
        .neighbours
        .into_iter()
        .map(|n| (n.solid, n.overlaps))
        .collect())
}

/// The test-support door to `band_reach` alone, for a fillet request:
/// its links resolved, walked into chains and broken at their turns as
/// the battery builds the verdict's chains; predicate 3 run on each
/// link, since a torus band is minted only on its token, and the bands
/// minted as the battery mints them; and no other predicate but the
/// carve's plan of what the verdict consumes (`consume::plan`) — so a
/// row can pin the reach on a body some earlier
/// predicate or door refuses, over the chains production meters. No
/// predicate 6 runs, so it knows no mixed corner, and one with all
/// three edges requested refuses as a verdict the body disagrees with.
/// Compiled into no shipped build.
///
/// # Errors
///
/// `band_reach`'s, predicate 3's and the plan's, and whatever resolving
/// a link or classifying a junction refuses.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[cfg(any(test, feature = "test-support"))]
pub fn band_reach_for_tests<T: topo::AtRestPolicy + Bounds>(
    req: &super::BlendRequest<'_, T>,
    decide: (Band, Tol),
) -> Result<(), BlendError> {
    let Reached { consumed, .. } = reached_for_tests(req, decide)?;
    consumed.map_or(Ok(()), |consumed| {
        super::consume::plan(req.body, &consumed).map(|_| ())
    })
}

/// [`band_reach`] over the chains of [`band_reach_for_tests`]'s walk.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the reach
// meter, deciding only the meter's own question
#[cfg(any(test, feature = "test-support"))]
fn reached_for_tests<T: topo::AtRestPolicy + Bounds>(
    req: &super::BlendRequest<'_, T>,
    (band, tol): (Band, Tol),
) -> Result<Reached, BlendError> {
    let mut links = Vec::with_capacity(req.meets.len());
    for meet in &req.meets {
        let super::chain::Meet::Edge(edge) = *meet else {
            return Err(super::surgery::unbuilt_geometry(
                meet.entity(),
                "the reach's test door reads a request of edges",
            ));
        };
        if let super::battery::Resolved::Link(link) =
            super::battery::resolve_link(req.body, edge, req.size, band, BlendKind::Fillet)?
        {
            links.push(link);
        }
    }
    let (chains, _) =
        super::battery::split_at_decided_turns(req.body, super::chain::walk_chains(links), band)?;
    let chains = super::battery::regulated(chains, super::BlendKind::Fillet, band)
        .map_err(super::battery::NotRegulated::refusal)?;
    let chains = super::battery::minted(chains)?;
    band_reach(
        req.body,
        (&chains, &[], &[], &[], &[]),
        req.size,
        BlendKind::Fillet,
        (band, tol),
        Unclear::new(),
    )
}

#[cfg(test)]
mod foot_rows {
    use geom::Curve3;
    use geom_core::interval::Interval;
    use geom_core::lift::Embed;
    use geom_core::{Point3, Real, Size, Vec3};
    use topo::{EdgeKey, EntityId};

    use super::super::BlendError;
    use super::foot_on;

    /// The refusal's detail, or `None` where a foot is read.
    fn refused<T: Real>(r: Result<Point3<T>, BlendError>) -> Option<&'static str> {
        match r {
            Ok(_) => None,
            Err(BlendError::BodyNotIntact { detail, .. }) => Some(detail),
            Err(other) => Some(Box::leak(format!("{other:?}").into_boxed_str())),
        }
    }

    /// **A station point on a trimline circle's axis has every point of
    /// the circle for its foot, and the station refuses naming that**,
    /// at `f64` and at `Interval`, with centres out to `1e9`: no sector
    /// through one foot is the band's. A few ulps of the centre's own
    /// magnitude beside the axis, the foot is the circle's point at the
    /// point's angle. A line's foot is its projection, and an ellipse's
    /// is not read in closed form. Red where the axis point is read at a
    /// parameter (the seed's point, a foot).
    #[test]
    #[allow(clippy::panic)]
    fn a_station_point_on_a_trimline_circles_axis_is_refused_as_every_points_foot() {
        let at = EntityId::Edge(EdgeKey::default());
        let thin = |p: Point3<f64>| {
            Point3::new(
                Interval::from_f64(p.x),
                Interval::from_f64(p.y),
                Interval::from_f64(p.z),
            )
        };
        for o in [0.0, 1e3, 1e6, 1e9] {
            let centre = Point3::new(o, -o, o);
            let c = Curve3::circle(centre, Vec3::unit_z(), Size::fixture(3.0), Vec3::unit_x());
            let ci: Curve3<Interval> = c.fixture_at(Embed);
            let p = Point3::new(o, -o, o + 4.0);
            for detail in [
                refused(foot_on(&c, p, at)),
                refused(foot_on(&ci, thin(p), at)),
            ] {
                assert!(
                    detail.is_some_and(|d| d.contains("axis")),
                    "{o:e}: the refusal names the axis: {detail:?}"
                );
            }
            let ulp = f64::EPSILON * o.abs().max(1.0);
            let beside = Point3::new(o + 4.0 * ulp, -o, o + 4.0);
            let Ok(f) = foot_on(&c, beside, at) else {
                panic!("{o:e}: a foot 4 ulps beside the axis")
            };
            assert!(
                f.equals_exactly(Point3::new(o + 3.0, -o, o)),
                "{o:e}: the circle's point at angle 0: {f:?}"
            );
            assert!(
                foot_on(&ci, thin(beside), at).is_ok(),
                "{o:e}: a foot at the box"
            );
        }
        let line = Curve3::Line(geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        });
        let Ok(f) = foot_on(&line, Point3::new(0.5, 0.0, 4.0), at) else {
            panic!("a line's foot")
        };
        assert!(
            f.equals_exactly(Point3::new(0.5, 0.0, 0.0)),
            "a line's projection: {f:?}"
        );
        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(2.0),
            Size::fixture(1.0),
        ));
        let detail = refused(foot_on(&ellipse, Point3::new(0.0, 0.0, 4.0), at));
        assert!(
            detail.is_some_and(|d| d.contains("neither a line nor a circle")),
            "an ellipse's foot is not read in closed form: {detail:?}"
        );
    }
}

#[cfg(test)]
mod tests {
    use geom_core::sym::revalue::revalue;
    use geom_core::sym::with_session;
    use geom_core::{ParamSymbol, Sym, SymBudget};

    use geom_core::{Point3, Vec3};

    use super::super::BlendError;
    use super::{Bound, Cell, SheetFn, Unclear};

    /// **A tie on the margin names the least entity, in every read
    /// order**: two faces read inside at one depth, and two read as
    /// bounds at one margin, refuse naming the lesser key whichever is
    /// read first.
    #[test]
    #[allow(clippy::expect_used, clippy::panic)]
    fn a_margin_tie_names_the_least_entity_in_either_order() {
        use super::super::{BlendDecision, BlendError, Convexity, battery::classified};
        use geom_core::{Band, Sign, Tol};
        use topo::{EntityId, FaceKey};
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let body = crate::test_support::cube::<f64>(1.0, Tol::witness());
        let mut faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        faces.sort_unstable();
        let (lo, hi) = (faces[0], faces[1]);
        let at = |e: &BlendError| match e {
            BlendError::WhollyInside { at, .. } | BlendError::FaceClearance { at, .. } => *at,
            other => panic!("not a reach refusal: {other:?}"),
        };
        let decision = BlendDecision::FaceClearance;
        let inside = |f: FaceKey| BlendError::WhollyInside {
            at: EntityId::Face(f),
            chain: Convexity::Convex,
            margin: classified(decision, -0.25, band, Sign::Negative),
        };
        let bound = |f: FaceKey| BlendError::FaceClearance {
            at: EntityId::Face(f),
            chain: Convexity::Convex,
            margin: classified(decision, -0.25, band, Sign::Negative),
            bounded: true,
        };
        for order in [[lo, hi], [hi, lo]] {
            let mut u = Unclear::<f64>::new();
            for f in order {
                u.unconsumed_inside(-0.25, inside(f));
            }
            let Err(e) = u.verdict() else {
                panic!("two inside readings the carve does not take refuse")
            };
            assert_eq!(at(&e), EntityId::Face(lo), "inside, read {order:?}");
            let mut u = Unclear::<f64>::new();
            for f in order {
                u.bound(-0.25, bound(f));
            }
            let Err(e) = u.verdict() else {
                panic!("two bounds refuse")
            };
            assert_eq!(at(&e), EntityId::Face(lo), "bound, read {order:?}");
        }
    }

    /// **A cell's corners are computed values**: box arithmetic over the
    /// faces' certified boxes produced them in `f64`, so at `Sym` each
    /// is an unknown, and what the cell derives from them (its centre,
    /// its lever) re-values to nothing rather than to the build's own
    /// numbers.
    #[test]
    fn a_cells_corners_enter_as_computed_values() {
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let none = |_: ParamSymbol| None::<f64>;
        let (revalued, _) = with_session(budget, || {
            let cell = Cell::<Sym<f64>>::new([0.0, -1.0, 0.5], [1.0, 2.0, 3.5]);
            [cell.lo.x, cell.hi.z, cell.c.y, cell.lever].map(|v| revalue(v.node(), &none))
        });
        assert_eq!(
            revalued, [None; 4],
            "a corner, the centre and the lever are unknowns, not the constants the box read"
        );
    }

    /// The rod `ρ ≤ ½` about `z` over `z ∈ [0, 1]`, a wall face of it,
    /// and that face's stored cylinder.
    #[allow(clippy::expect_used)]
    fn rod<T: topo::AtRestPolicy>() -> (topo::Body<T>, topo::FaceKey, geom::Surface<T>) {
        use geom_core::{Point2, Tol};
        let half = T::from_f64(0.5);
        let body = crate::test_support::prism_at(
            vec![
                (Point2::new(-half, T::zero()), T::one()),
                (Point2::new(half, T::zero()), T::one()),
            ],
            T::zero(),
            T::one(),
            Tol::witness(),
        );
        let mut faces: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
        faces.sort_unstable();
        let (wall, stored) = faces
            .into_iter()
            .find_map(|f| {
                let s = body.face_surface(f).ok()?;
                matches!(s, geom::Surface::Cylinder { .. }).then(|| (f, s.clone()))
            })
            .expect("the rod's wall");
        (body, wall, stored)
    }

    /// The unit axis `cos t · z + sin t · x` through the origin.
    fn leaning<T: geom_core::Real>(t: f64) -> geom::Line<T> {
        geom::Line {
            origin: Point3::new(T::zero(), T::zero(), T::zero()),
            dir: geom_core::UnitVec3::along(Vec3::new(
                T::from_f64(t.sin()),
                T::zero(),
                T::from_f64(t.cos()),
            )),
        }
    }

    /// The witness band.
    #[allow(clippy::expect_used)]
    fn band() -> geom_core::Band {
        geom_core::Band::linear(geom_core::Tol::witness()).expect("the witness band")
    }

    /// The rod's wall stored with its origin `along` metres up its axis.
    #[allow(clippy::expect_used, clippy::panic)]
    fn stored_at<T: geom_core::Real>(s: &geom::Surface<T>, along: f64) -> geom::Surface<T> {
        let geom::Surface::Cylinder { frame, radius } = s.clone() else {
            panic!("the rod's wall is a cylinder")
        };
        geom::Surface::Cylinder {
            frame: frame.with_origin(frame.origin() + frame.axis() * T::from_f64(along)),
            radius,
        }
    }

    /// The unit ball's cap above `y = ½`, revolved about `y`, and its one
    /// sphere face, which holds the pole `+y` at its meridian's tip.
    #[allow(clippy::expect_used)]
    fn cap<T: topo::AtRestPolicy>() -> (topo::Body<T>, topo::FaceKey) {
        use geom_core::{Point2, Tol};
        let (h, a) = (0.5_f64, 0.75_f64.sqrt());
        let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
        let bulge = T::from_f64((core::f64::consts::PI / 12.0).tan());
        let body = crate::test_support::revolved_about_y_at(
            vec![
                (p(0.0, h), T::zero()),
                (p(a, h), bulge),
                (p(0.0, 1.0), T::zero()),
            ],
            crate::Revolution::Full,
            Tol::witness(),
        );
        let mut faces: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
        faces.sort_unstable();
        let face = faces
            .into_iter()
            .find(|&f| {
                body.face_surface(f)
                    .is_ok_and(|s| matches!(s, geom::Surface::Sphere { .. }))
            })
            .expect("the cap's sphere face");
        (body, face)
    }

    /// **A pip's clip reads its sphere face's window**: the bowl a ball
    /// of radius `½` about `(0, 0, 0.2)`, poled along `z`, leaves in the
    /// plate below `z = 0`, read about an axis `0.2` rad off `z`, reaches
    /// no higher along it than its rim, `√0.21·sin 0.2`, where the ball
    /// alone reaches `0.2·cos 0.2 + ½`. Red where the sphere arm's
    /// window is dropped from the face's cover.
    #[test]
    #[allow(clippy::expect_used, clippy::panic)]
    fn a_pips_clip_reads_its_window_along_the_axis() {
        use super::sheet_clip;
        use geom_core::{Tol, Vec3};
        let band = band();
        let tol = Tol::witness();
        let plate = crate::test_support::brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), tol);
        let ball = crate::test_support::ball_poled_z(0.5, Vec3::new(0.0, 0.0, 0.2), tol);
        let body =
            crate::test_support::realized(topo::boolean::BooleanOp::Subtract, &plate, &ball, tol);
        let bowl = body
            .faces()
            .map(|(k, _)| k)
            .find(|&f| {
                body.face_surface(f)
                    .is_ok_and(|s| matches!(s, geom::Surface::Sphere { .. }))
            })
            .expect("the pip's bowl");
        let t = 0.2_f64;
        let axis = leaning::<f64>(t);
        let Some([_, _, z0, z1]) = sheet_clip(&body, bowl, axis, band) else {
            panic!("the bowl clips")
        };
        let rim = 0.21_f64.sqrt() * t.sin();
        let low = 0.2 * t.cos() - 0.5;
        assert!(
            (z1 - rim).abs() < 1e-12 + 8.0 * tol.eps() && z0 <= low + 1e-9,
            "the bowl's span along the axis runs up to its rim {rim}: {z0}..{z1}"
        );
    }

    /// **A ring's cap stands its bore's radius off the axis**: the
    /// annulus `½ ≤ ρ ≤ 1` about `z`, read about `z`, places the axis's
    /// pierce in its bore, so its clip's nearest is the bore circle's
    /// `½` and its farthest the rim's `1`, at `f64` and at `Interval`.
    /// Red where the clip's nearest reads the cover's ball (`0`) rather
    /// than [`topo::face_nearest`].
    #[test]
    #[allow(clippy::panic)]
    fn a_rings_clip_stands_its_bore_off_the_axis() {
        use super::sheet_clip;
        use geom_core::test_support::RawEnds as _;
        let band = band();
        let loops = vec![
            vec![(1.0, 0.0, 1.0), (-1.0, 0.0, 1.0)],
            vec![(0.5, 0.0, -1.0), (-0.5, 0.0, -1.0)],
        ];
        macro_rules! caps {
            ($t:ty) => {{
                let body = extrude::<$t>(&loops);
                let axis = leaning::<$t>(0.0);
                let mut faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
                faces.sort_unstable();
                faces
                    .into_iter()
                    .filter(|&f| {
                        body.face_surface(f)
                            .is_ok_and(|s| matches!(s, geom::Surface::Plane { .. }))
                    })
                    .map(|f| {
                        sheet_clip(&body, f, axis, band).map(|[r0, r1, _, _]| (r0.lo(), r1.hi()))
                    })
                    .collect::<Vec<_>>()
            }};
        }
        let tol = 1e-9;
        for (scalar, caps) in [
            ("f64", caps!(f64)),
            ("Interval", caps!(geom_core::interval::Interval)),
        ] {
            assert_eq!(caps.len(), 2, "{scalar}: the ring's two caps");
            for cap in caps {
                let Some((r0, r1)) = cap else {
                    panic!("{scalar}: a cap clips")
                };
                assert!(
                    (r0 - 0.5).abs() < tol && (r1 - 1.0).abs() < tol,
                    "{scalar}: the cap's radial clip is [½, 1]: {r0}..{r1}"
                );
            }
        }
    }

    /// **A sheet rectangle is empty only on a width surely negative past
    /// the band**: a width of `−1` misses; an exact touch (`ρ0 = ρ1`) and
    /// a width of `−10⁻¹⁵`, within the band, are metered. Red where the
    /// miss is read by the raw sign of the width, which skips the
    /// in-band one.
    #[test]
    fn a_sheet_rectangle_misses_only_on_a_decided_gap() {
        use super::misses;
        let band = band();
        for (what, rect, want) in [
            ("a gap", [1.0, 0.0, 0.0, 1.0], true),
            ("a touch", [1.0, 1.0, 0.0, 1.0], false),
            ("in band", [1.0 + 1e-15, 1.0, 0.0, 1.0], false),
            ("a gap along the axis", [0.0, 1.0, 1.0, 0.0], true),
            (
                "an axial touch in band",
                [0.0, 1.0, 1.0, 1.0 - 1e-15],
                false,
            ),
        ] {
            assert_eq!(misses::<f64>(rect, band), want, "{what}: {rect:?}");
        }
    }

    /// **A wall's clip is its boundary's span along the axis**: the rod's
    /// wall read about an axis leaning half the zero band off its own
    /// clips to `[0, 1]` along it and to the rod's radius off it, at
    /// `f64` and at `Interval`. Red where the clip reads the wall's whole
    /// box rather than its cover's range along the axis.
    #[test]
    #[allow(clippy::panic)]
    fn the_clip_reads_the_walls_span() {
        use super::sheet_clip;
        use geom_core::test_support::RawEnds as _;
        let band = band();
        macro_rules! clip {
            ($t:ty) => {{
                let (body, wall, _) = rod::<$t>();
                let axis = leaning::<$t>(0.5 * band.zero());
                let Some([r0, r1, z0, z1]) = sheet_clip(&body, wall, axis, band) else {
                    panic!("the wall clips")
                };
                [r0.lo(), r1.hi(), z0.lo(), z1.hi()]
            }};
        }
        // The lean tips the wall's ends by its radius times the lean.
        let tol = band.zero();
        for (scalar, [r0, r1, z0, z1]) in [
            ("f64", clip!(f64)),
            ("Interval", clip!(geom_core::interval::Interval)),
        ] {
            assert!(
                z0 <= 0.0 && z1 >= 1.0 && z1 - z0 < 1.0 + tol,
                "{scalar}: the span holds the wall's [0, 1] and little else: {z0}..{z1}"
            );
            assert!(
                r0 >= 0.0 && r1 >= 0.5 && r1 < 0.5 + tol,
                "{scalar}: the radial clip reaches the radius and little past it: {r0}..{r1}"
            );
        }
    }

    /// A profile loop as an `(x, y, bulge)` vertex chain.
    type Chain = Vec<(f64, f64, f64)>;

    /// The clip corpus: each fixture a list of profile loops (outer
    /// first) as `(x, y, bulge)` chains, extruded over `z ∈ [0, 1]` —
    /// a full rod, a half-rod, a 270° and a 90° circular segment (walls
    /// that do and do not wrap past a tilted axis's extremes), a disc
    /// with an off-centre bore (a holed cap, an off-axis bore wall), and
    /// a square (planar walls).
    fn clip_fixtures() -> Vec<(&'static str, Vec<Chain>)> {
        let q = core::f64::consts::FRAC_PI_4;
        let big = (3.0 * core::f64::consts::PI / 8.0).tan();
        let (c, s) = (0.3f64.cos(), 0.3f64.sin());
        vec![
            ("rod", vec![vec![(-0.5, 0.0, 1.0), (0.5, 0.0, 1.0)]]),
            ("half-rod", vec![vec![(-0.5, 0.0, 1.0), (0.5, 0.0, 0.0)]]),
            (
                "major-segment",
                vec![vec![
                    (0.5 * q.cos(), 0.5 * q.sin(), big),
                    (0.5 * q.cos(), -0.5 * q.sin(), 0.0),
                ]],
            ),
            (
                "minor-segment",
                vec![vec![
                    (0.5 * q.cos(), -0.5 * q.sin(), 1.0 / big),
                    (0.5 * q.cos(), 0.5 * q.sin(), 0.0),
                ]],
            ),
            (
                "bored",
                vec![
                    vec![(c, s, 1.0), (-c, -s, 1.0)],
                    vec![(0.6, 0.0, -1.0), (0.2, 0.0, -1.0)],
                ],
            ),
            (
                "square",
                vec![vec![
                    (-0.5, -0.5, 0.0),
                    (0.5, -0.5, 0.0),
                    (0.5, 0.5, 0.0),
                    (-0.5, 0.5, 0.0),
                ]],
            ),
        ]
    }

    fn extrude<T: topo::AtRestPolicy>(loops: &[Chain]) -> topo::Body<T> {
        use geom_core::Point2;
        let loops = loops
            .iter()
            .map(|l| {
                profile::test_support::bulge_loop(
                    l.iter()
                        .map(|&(x, y, b)| {
                            (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b))
                        })
                        .collect(),
                )
            })
            .collect();
        crate::test_support::extruded(
            profile::SketchPlane::xy(),
            loops,
            T::one(),
            geom_core::Tol::witness(),
        )
    }

    /// Ordered samples of each boundary loop of `face`.
    #[allow(clippy::expect_used)]
    fn boundary_samples(body: &topo::Body<f64>, face: topo::FaceKey) -> Vec<Vec<Point3<f64>>> {
        let f = body.face(face).expect("the face");
        let mut out = Vec::new();
        for (_, l, _) in f.loops() {
            let topo::LoopBoundary::Cycle { first } = l.boundary else {
                continue;
            };
            let mut pts = Vec::new();
            for he in body.loop_cycle(first).expect("its cycle") {
                let h = body.get_half_edge(he).expect("a half-edge");
                let e = body.get_edge(h.edge).expect("its edge");
                let cert = body
                    .get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .expect("a certified curve");
                let (t0, t1) = cert.params();
                for k in 0..48 {
                    let s = f64::from(k) / 48.0;
                    let s = if e.he_plus == he { s } else { 1.0 - s };
                    pts.push(cert.carrier().eval(t0 + (t1 - t0) * s));
                }
            }
            out.push(pts);
        }
        out
    }

    /// Points of a face of a z-extrusion: a wall's boundary points
    /// spread over `z ∈ [0, 1]`; a cap's grid points the boundary winds
    /// about, clear of it by 0.01.
    fn face_samples(
        body: &topo::Body<f64>,
        face: topo::FaceKey,
        s: &geom::Surface<f64>,
    ) -> Vec<Point3<f64>> {
        let loops = boundary_samples(body, face);
        let all: Vec<Point3<f64>> = loops.iter().flatten().copied().collect();
        let mut out = all.clone();
        match s {
            geom::Surface::Cylinder { .. } => {
                for p in &all {
                    out.extend((0..=4).map(|j| Point3::new(p.x, p.y, f64::from(j) / 4.0)));
                }
            }
            geom::Surface::Plane { frame, .. } => {
                let origin = frame.origin();
                let pi = core::f64::consts::PI;
                for i in 0..=40 {
                    for j in 0..=40 {
                        let (x, y) = (-1.0 + f64::from(i) / 20.0, -1.0 + f64::from(j) / 20.0);
                        let clear = all.iter().all(|p| (p.x - x).hypot(p.y - y) > 0.01);
                        let mut w = 0.0;
                        for l in &loops {
                            for k in 0..l.len() {
                                let (p, q) = (l[k], l[(k + 1) % l.len()]);
                                let d = (q.y - y).atan2(q.x - x) - (p.y - y).atan2(p.x - x);
                                w += (d + pi).rem_euclid(2.0 * pi) - pi;
                            }
                        }
                        if clear && w.abs() > 3.0 {
                            out.push(Point3::new(x, y, origin.z));
                        }
                    }
                }
            }
            _ => {}
        }
        out
    }

    /// The unit axis at polar angle `t` from `z`, azimuth `phi`.
    fn polar(t: f64, phi: f64) -> Vec3<f64> {
        Vec3::new(t.sin() * phi.cos(), t.sin() * phi.sin(), t.cos())
    }

    /// Leans of the trace's axis off `z`: coaxial, within the zero
    /// band, through ⊥ (exactly, and either side of it within and past
    /// a band), to antiparallel.
    fn clip_leans() -> Vec<f64> {
        let h = core::f64::consts::FRAC_PI_2;
        let pi = core::f64::consts::PI;
        vec![
            0.0,
            0.9 * band().zero(),
            1.0e-3,
            0.3,
            1.2,
            1.5,
            h - 1.0e-3,
            h - 1.0e-6,
            h - 3.0 * band().escalate(),
            h,
            h + 1.0e-4,
            2.0,
            3.0,
            pi - 1.0e-9,
            pi,
        ]
    }

    /// **A clip holds its face at every pose**: on every cylinder and
    /// plane face of the corpus, and on the sphere face of the cap
    /// ([`cap`]), about axes at every lean, three azimuths and seven
    /// origins (through a cap, near a rim, inside the bore, outside the
    /// body, far below, at a cap corner), every sampled face point lies
    /// in the clip `sheet_clip` reads, at `f64` and at `Interval`. A wall
    /// ⊥ the axis is clipped too: `z` is constant along its rulings.
    #[allow(clippy::expect_used)]
    #[test]
    fn a_clip_holds_its_face_at_every_pose() {
        use super::sheet_clip;
        use geom_core::Real;
        use geom_core::interval::Interval;
        use geom_core::test_support::RawEnds as _;
        let band = band();
        let origins = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(0.1, -0.2, 0.3),
            Point3::new(0.45, 0.0, 0.5),
            Point3::new(0.4, 0.0, 0.5),
            Point3::new(2.0, 1.0, 0.0),
            Point3::new(0.0, 0.0, -7.0),
            Point3::new(0.49, 0.49, 1.0),
        ];
        macro_rules! read {
            ($c:expr) => {
                $c.map(|[r0, r1, z0, z1]| [r0.lo(), r1.hi(), z0.lo(), z1.hi()])
            };
        }
        #[allow(clippy::expect_used)]
        fn surface<T: geom_core::Real>(b: &topo::Body<T>, k: topo::FaceKey) -> geom::Surface<T> {
            b.face_surface(k).cloned().expect("the face's surface")
        }
        let iv = |x: f64| Interval::from_f64(x);
        let (mut clipped, mut perpendicular_walls, mut bad) = (0usize, 0usize, Vec::new());
        for (name, loops) in clip_fixtures() {
            let body = extrude::<f64>(&loops);
            let ibody = extrude::<Interval>(&loops);
            let mut faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
            faces.sort_unstable();
            let mut ifaces: Vec<_> = ibody.faces().map(|(k, _)| k).collect();
            ifaces.sort_unstable();
            assert_eq!(faces.len(), ifaces.len(), "{name}: the twin bodies' faces");
            for (&f, &fi) in faces.iter().zip(&ifaces) {
                let s = surface(&body, f);
                if !matches!(
                    s,
                    geom::Surface::Cylinder { .. } | geom::Surface::Plane { .. }
                ) {
                    continue;
                }
                let pts = face_samples(&body, f, &s);
                assert!(pts.len() > 50, "{name} {f:?}: the face's samples");
                for t in clip_leans() {
                    for phi in [0.0, 0.7, 2.0] {
                        let a = polar(t, phi);
                        let ai = Vec3::new(iv(a.x), iv(a.y), iv(a.z));
                        for o in origins {
                            let oi = Point3::new(iv(o.x), iv(o.y), iv(o.z));
                            for (scalar, clip) in [
                                (
                                    "f64",
                                    read!(sheet_clip(
                                        &body,
                                        f,
                                        geom::Line {
                                            origin: o,
                                            dir: geom::stated_direction(a)
                                        },
                                        band
                                    )),
                                ),
                                (
                                    "Interval",
                                    read!(sheet_clip(
                                        &ibody,
                                        fi,
                                        geom::Line {
                                            origin: oi,
                                            dir: geom_core::UnitVec3::along(ai)
                                        },
                                        band
                                    )),
                                ),
                            ] {
                                let Some([r0, r1, z0, z1]) = clip else {
                                    continue;
                                };
                                clipped += 1;
                                let wall = matches!(s, geom::Surface::Cylinder { .. });
                                perpendicular_walls +=
                                    usize::from(wall && t == core::f64::consts::FRAC_PI_2);
                                // The samples are `f64` evaluations, so a
                                // point is held to their rounding.
                                let tol =
                                    64.0 * f64::EPSILON * (8.0 + (o - Point3::origin()).norm());
                                let worst = pts
                                    .iter()
                                    .map(|p| {
                                        let v = *p - o;
                                        let z = v.dot(a);
                                        let rho = (v - a * z).norm();
                                        (r0 - rho).max(rho - r1).max(z0 - z).max(z - z1)
                                    })
                                    .fold(f64::NEG_INFINITY, f64::max);
                                if worst > tol {
                                    bad.push(format!(
                                        "{name} {f:?} {scalar} lean {t} phi {phi} o {o:?}: \
                                         its clip [{r0}, {r1}] × [{z0}, {z1}] misses a face \
                                         point by {worst}"
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
        // The cap's sphere face: the unit sphere above `y = ½`.
        let (body, f) = cap::<f64>();
        let (ibody, fi) = cap::<Interval>();
        // The face is one half-turn of the cap: its half is the side of
        // its seam plane its cover's box lies on.
        let (lo, hi) = topo::face_cover(&body, f, band)
            .expect("the cap has a cover")
            .box_in(&geom::cover::BoxAxes::World);
        let half = |p: &Point3<f64>| {
            [(p.x, lo.x, hi.x), (p.z, lo.z, hi.z)]
                .iter()
                .all(|&(x, l, h)| x >= l - 1e-9 && x <= h + 1e-9)
        };
        let mut pts = Vec::new();
        for i in 0..=24 {
            let lat = (0.5_f64).asin()
                + (core::f64::consts::FRAC_PI_2 - 0.5_f64.asin()) * f64::from(i) / 24.0;
            for j in 0..48 {
                let lon = core::f64::consts::TAU * f64::from(j) / 48.0;
                let p = Point3::new(lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin());
                if half(&p) {
                    pts.push(p);
                }
            }
        }
        assert!(pts.len() > 400, "the cap's half's samples: {}", pts.len());
        let mut sphere_clips = 0usize;
        for t in clip_leans() {
            for phi in [0.0, 0.7, 2.0] {
                let a = polar(t, phi);
                let ai = Vec3::new(iv(a.x), iv(a.y), iv(a.z));
                for o in origins {
                    let oi = Point3::new(iv(o.x), iv(o.y), iv(o.z));
                    for (scalar, clip) in [
                        (
                            "f64",
                            read!(sheet_clip(
                                &body,
                                f,
                                geom::Line {
                                    origin: o,
                                    dir: geom::stated_direction(a)
                                },
                                band
                            )),
                        ),
                        (
                            "Interval",
                            read!(sheet_clip(
                                &ibody,
                                fi,
                                geom::Line {
                                    origin: oi,
                                    dir: geom_core::UnitVec3::along(ai)
                                },
                                band
                            )),
                        ),
                    ] {
                        let Some([r0, r1, z0, z1]) = clip else {
                            continue;
                        };
                        sphere_clips += 1;
                        let tol = 64.0 * f64::EPSILON * (8.0 + (o - Point3::origin()).norm());
                        let worst = pts
                            .iter()
                            .map(|p| {
                                let v = *p - o;
                                let z = v.dot(a);
                                let rho = (v - a * z).norm();
                                (r0 - rho).max(rho - r1).max(z0 - z).max(z - z1)
                            })
                            .fold(f64::NEG_INFINITY, f64::max);
                        if worst > tol {
                            bad.push(format!(
                                "the cap {scalar} lean {t} phi {phi} o {o:?}: its clip \
                                 [{r0}, {r1}] × [{z0}, {z1}] misses a face point by {worst}"
                            ));
                        }
                    }
                }
            }
        }
        assert!(sphere_clips > 500, "the cap reads clips: {sphere_clips}");
        assert!(clipped > 5000, "the corpus reads clips: {clipped}");
        assert!(
            perpendicular_walls > 0,
            "walls ⊥ the axis are clipped: {perpendicular_walls}"
        );
        assert!(
            bad.is_empty(),
            "{} clips miss their face:\n{}",
            bad.len(),
            bad[..bad.len().min(40)].join("\n")
        );
    }

    /// **A sheet slack does not move with where a plane's or a
    /// cylinder's origin is stored**: about an axis leaning half the zero
    /// band, over a box of half-width 2 about the origin, the rod's wall
    /// stored up to 1e5 m along its axis, and a plane `z = 1` stored up to
    /// 1e5 m across itself, each read one slack within rounding, a few
    /// zero bands and not none. Read at the stored origin, the far
    /// storage's slack was about 1e5 zero bands.
    #[test]
    #[allow(clippy::panic)]
    fn a_sheet_slack_reads_one_value_at_every_stored_origin() {
        use super::sheet_fn;
        let band = band();
        let (_, _, wall) = rod::<f64>();
        let axis = leaning::<f64>(0.5 * band.zero());
        let reach = (Point3::new(-2.0, -2.0, -2.0), Point3::new(2.0, 2.0, 2.0));
        let plane_at = |x: f64| geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(x, 0.0, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        for (what, at) in [
            (
                "the wall",
                &(|along: f64| stored_at(&wall, along)) as &dyn Fn(f64) -> geom::Surface<f64>,
            ),
            ("the plane", &plane_at),
        ] {
            let slack = |along: f64| match sheet_fn(&at(along), axis, reach) {
                Some((_, slack)) => slack,
                None => panic!("{what} stored {along} m along: a sheet form"),
            };
            let base = slack(0.0);
            assert!(
                base > 0.0 && base < 10.0 * band.zero(),
                "{what}: a slack of a few zero bands, the lean read: {base}"
            );
            for along in [-3.0, 1.0e3, 1.0e5] {
                let s = slack(along);
                assert!(
                    (s - base).abs() <= 0.1 * band.zero(),
                    "{what} stored {along} m along: the base storage's slack {base}, read {s}"
                );
            }
        }
    }

    /// **A sheet slack encloses the distance it stands for**: for a
    /// cylinder and a plane at seven leans of their own, stored at four
    /// places along or across themselves, in three reach boxes (one 1e4 m
    /// out), about axes at every lean, `|d(x) − f(ρ, z)| ≤ slack` at the
    /// box's 5×5×5 grid points.
    #[test]
    fn a_sheet_slack_encloses_the_distance() {
        use super::sheet_fn;
        let boxes = [
            (Point3::new(-2.0, -2.0, -2.0), Point3::new(2.0, 2.0, 2.0)),
            (Point3::new(50.0, -3.0, 40.0), Point3::new(51.0, -2.0, 41.0)),
            (
                Point3::new(-1e4, 0.0, 1e4),
                Point3::new(-1e4 + 0.1, 0.1, 1e4 + 0.1),
            ),
        ];
        let (mut read, mut bad) = (0usize, Vec::new());
        let o = Point3::origin();
        for t in clip_leans() {
            let a = polar(t, 0.4);
            for own in [
                0.0,
                1e-9,
                1e-6,
                1e-3,
                0.5,
                2.0,
                core::f64::consts::PI - 1e-7,
            ] {
                let b = polar(own, 1.3);
                let in_plane = b.cross(Vec3::new(1.0, 0.2, 0.0));
                for along in [0.0, -3.0, 1e3, 1e5] {
                    let cylinder = geom::Surface::Cylinder {
                        frame: geom::Frame::new(
                            Point3::new(0.3, -0.1, 0.0) + b * along,
                            b * 3.0,
                            b.cross(Vec3::new(0.3, 1.0, 0.1)).normalize(),
                        ),
                        radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
                    };
                    let plane = geom::Surface::Plane {
                        frame: geom::Frame::new(
                            Point3::new(0.0, 0.0, 1.0) + in_plane * along,
                            b,
                            in_plane.normalize(),
                        ),
                    };
                    let distance = |s: &geom::Surface<f64>, x: Point3<f64>| match *s {
                        geom::Surface::Cylinder { frame, radius, .. } => {
                            let (origin, axis) = (frame.origin(), frame.axis());
                            let (v, n) = (x - origin, axis.normalize());
                            (v - n * v.dot(n)).norm() - radius.get()
                        }
                        geom::Surface::Plane { frame, .. } => {
                            let (origin, normal) = (frame.origin(), frame.axis());
                            (x - origin).dot(normal.normalize())
                        }
                        _ => f64::NAN,
                    };
                    for s in [cylinder, plane] {
                        for (lo, hi) in boxes {
                            let axis = geom::Line {
                                origin: o,
                                dir: geom_core::UnitVec3::along(a),
                            };
                            let Some((g, slack)) = sheet_fn(&s, axis, (lo, hi)) else {
                                continue;
                            };
                            read += 1;
                            // The row's own f64 rounding at these magnitudes.
                            let round = 1e-12 * (1.0 + lo.x.abs() + lo.z.abs() + along.abs());
                            let at = |l: f64, h: f64, m: i32| l + (h - l) * f64::from(m) / 4.0;
                            let mut worst = f64::NEG_INFINITY;
                            for i in 0..=4 {
                                for j in 0..=4 {
                                    for k in 0..=4 {
                                        let x = Point3::new(
                                            at(lo.x, hi.x, i),
                                            at(lo.y, hi.y, j),
                                            at(lo.z, hi.z, k),
                                        );
                                        let v = x - o;
                                        let z = v.dot(a);
                                        let rho = (v - a * z).norm();
                                        let gap = (distance(&s, x) - g.at(rho, z)).abs() - slack;
                                        worst = worst.max(gap - round);
                                    }
                                }
                            }
                            if worst > 0.0 || worst.is_nan() {
                                bad.push(format!(
                                    "lean {t}, own lean {own}, stored {along} along, {:?}, box {lo:?}: \
                                     slack {slack} short by {worst}",
                                    core::mem::discriminant(&s)
                                ));
                            }
                        }
                    }
                }
            }
        }
        assert!(read > 1000, "the row reads slacks: {read}");
        assert!(
            bad.is_empty(),
            "{} slacks short:\n{}",
            bad.len(),
            bad[..bad.len().min(40)].join("\n")
        );
    }

    /// **`tilt` reads the chord to the nearer of `±a`**: `2·sin(θ/2)`, θ
    /// that angle, near 0, ⊥ and π, for a unit, a short and a long `b` —
    /// within 4 ulp at `f64`, enclosed at `Interval`.
    #[test]
    fn tilt_reads_the_chord() {
        use super::tilt;
        use geom_core::Real;
        use geom_core::interval::Interval;
        use geom_core::test_support::RawEnds as _;
        let pi = core::f64::consts::PI;
        let iv = |v: Vec3<f64>| {
            Vec3::new(
                Interval::from_f64(v.x),
                Interval::from_f64(v.y),
                Interval::from_f64(v.z),
            )
        };
        let a = Vec3::new(0.0, 0.0, 1.0);
        for th in [
            0.0,
            1e-15,
            1e-12,
            1e-9,
            1e-6,
            0.3,
            pi / 2.0 - 1e-9,
            pi / 2.0,
            2.0,
            pi - 1e-6,
            pi - 1e-9,
            pi - 1e-12,
            pi,
        ] {
            for scale in [1.0, 1e-3, 7.0e3] {
                let b = Vec3::new(th.sin(), 0.0, th.cos()) * scale;
                let truth = 2.0 * (th.min(pi - th) / 2.0).sin();
                let f = tilt(b, a);
                assert!(
                    (f - truth).abs() <= 4.0 * f64::EPSILON * (1.0 + truth) + 1e-16,
                    "f64 tilt at θ {th}, ×{scale}: {f}, the chord {truth}"
                );
                // `b` is the rounded input: an outward margin of its rounding.
                let g = tilt(iv(b), iv(a));
                let m = 4.0 * f64::EPSILON;
                assert!(
                    g.lo() <= truth + m && g.hi() >= truth - m,
                    "Interval tilt at θ {th}, ×{scale}: [{}, {}] holds the chord {truth}",
                    g.lo(),
                    g.hi()
                );
            }
        }
    }

    /// **A sheet bound read as the band's own material takes its slack
    /// the other way**: `ρ − 1` about the `z` axis with slack `0.1`
    /// encloses the material `ρ ≤ 0.9` by `ρ ≤ 1.1`. A point at `ρ =
    /// 0.95`, and the cell `ρ ∈ [0.92, 0.95]`, lie in the enclosure but
    /// not certainly in the material: the plain readings are negative,
    /// the strict ones positive.
    #[test]
    fn a_sheet_bounds_strict_reading_takes_its_slack_the_other_way() {
        let sheet = Bound::Sheet {
            axis: geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            },
            f: SheetFn::Line {
                alpha: 1.0,
                beta: 0.0,
                gamma: -1.0,
            },
            slack: 0.1,
        };
        let x = Point3::new(0.95, 0.0, 0.0);
        let cell = Cell::<f64>::new([0.92, -0.01, -0.01], [0.95, 0.0, 0.01]);
        let (at, strict) = (sheet.at(x), sheet.at_strict(x));
        let (high, high_strict) = (sheet.high(&cell), sheet.high_strict(&cell));
        assert!(
            (at + 0.15).abs() < 1e-12 && (strict - 0.05).abs() < 1e-12,
            "at ρ = 0.95: plain {at}, strict {strict}"
        );
        assert!(
            high < 0.0 && high_strict > 0.0,
            "over the cell: plain {high}, strict {high_strict}"
        );
    }

    /// **A curve is read in a core over every point of each piece, and
    /// the reading tightens**: a unit circle about the origin against
    /// the half-space `x ≤ 1 − h` refuses for `h = 10⁻³`, its point at
    /// the parameter's seam a hair out (a piece's box must reach `σ·w/2`
    /// from its middle, which it does not at half that, nor at none);
    /// against `x ≤ 1.5` it reads within `[0.4, 0.5]`, a lower bound on
    /// the true `0.5` that the first quarter-circles to certify, at
    /// `≈ 0.008`, would leave far below.
    #[test]
    #[allow(clippy::expect_used)]
    fn a_curve_is_read_in_a_core_piecewise_and_tightened() {
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let core = |d: f64| {
            [Bound::Affine {
                n: Vec3::new(1.0, 0.0, 0.0),
                d,
            }]
        };
        let tau = core::f64::consts::TAU;
        let pieces = super::Allowed::fixed(super::EDGE_PIECES);
        assert_eq!(
            super::curve_in_core(
                super::Cell::new,
                1.0,
                &|t| circle.eval(t),
                (0.0, tau),
                &core(1.0 - 1e-3),
                pieces,
                band()
            )
            .err(),
            Some(super::Stop::Floor),
            "a circle a hair out of the core at its seam is not certified"
        );
        let deep = super::curve_in_core(
            super::Cell::new,
            1.0,
            &|t| circle.eval(t),
            (0.0, tau),
            &core(1.5),
            pieces,
            band(),
        )
        .expect("a circle half a unit inside the core certifies")
        .deep;
        assert!(
            (0.4..=0.5).contains(&deep),
            "the reading {deep} is a lower bound within a fifth of the true 0.5"
        );
    }

    fn allowed(size: usize) -> super::Allowed {
        static ROWS: geom_core::work::Counted = geom_core::work::Counted {
            name: "a_rows_pieces",
            unit: "pieces",
        };
        super::Allowed::fixed(geom_core::work::Cap::new(&ROWS, size))
    }

    /// How many pieces the cap that stopped a walk allowed; `None` at the
    /// floor.
    fn cap_of(stop: super::Stop) -> Option<usize> {
        stop.ran_out().map(geom_core::work::RanOut::allowed)
    }

    /// How many pieces the cap that left a reading open allowed; `None`
    /// at the floor.
    fn left_open(open: super::Open<'_>) -> Option<usize> {
        open().map(super::RanOut::allowed)
    }

    /// **A clearance walk says which of its two stops it met.** Every cell
    /// must clear, so a cell at its floor settles the walk, whatever a cell
    /// out of budget would read; so does a floor found below the cells that
    /// the budget left. A cell the grid gives back whole and a poisoned one
    /// are at their floor too. A cleared cell stops nothing.
    #[test]
    fn a_clearance_walk_out_of_cells_is_told_apart_from_one_at_the_floor() {
        const CLEAR: u8 = 0;
        const FINE: u8 = 1;
        // Not clear, both its halves clear.
        const OPEN: u8 = 2;
        // Not clear, a floor below it.
        const OVER: u8 = 3;
        const OPEN_THEN_FINE: u8 = 4;
        const FINE_THEN_OPEN: u8 = 5;
        const OPEN_TWICE: u8 = 6;
        const GRID: u8 = 7;
        const POISON: u8 = 8;
        let walk = |root: u8, cells: usize| {
            let read = |cell: &u8| {
                let (clear, width, halves) = match *cell {
                    CLEAR => (1.0, 1.0, [CLEAR; 2]),
                    FINE => (-1.0, 0.0, [CLEAR; 2]),
                    OPEN => (-1.0, 1.0, [CLEAR; 2]),
                    OVER => (-1.0, 1.0, [CLEAR, FINE]),
                    OPEN_THEN_FINE => (-1.0, 1.0, [OPEN, FINE]),
                    FINE_THEN_OPEN => (-1.0, 1.0, [FINE, OPEN]),
                    OPEN_TWICE => (-1.0, 1.0, [OPEN; 2]),
                    GRID => (-1.0, 1.0, [GRID; 2]),
                    _ => (f64::NAN, 1.0, [CLEAR; 2]),
                };
                super::Reading {
                    inner: clear,
                    off: None,
                    clear,
                    width,
                    halves,
                    narrower: *cell != GRID,
                }
            };
            let site = super::FACE_CELL_FINE;
            let done = super::clearance(root, site, |cell| *cell, read, allowed(cells), band());
            left_open(done.open)
        };
        assert_eq!(walk(CLEAR, 9), None, "a cleared face");
        assert_eq!(walk(OPEN, 1), Some(1), "the cap");
        assert_eq!(walk(FINE, 9), None, "the floor");
        assert_eq!(walk(FINE, 1), None, "both in one cell");
        assert_eq!(walk(OVER, 1), None, "a floor below the cell");
        assert_eq!(walk(OPEN_THEN_FINE, 2), None, "the cap, then the floor");
        assert_eq!(walk(FINE_THEN_OPEN, 2), None, "the floor, then the cap");
        assert_eq!(walk(OPEN_TWICE, 2), Some(2), "one cap, met twice");
        assert_eq!(walk(GRID, 1), None, "the grid halves it no further");
        assert_eq!(walk(POISON, 1), None, "a poisoned reading");
    }

    /// **The look for a floor reads each piece it is left with once**, and
    /// opens [`super::FLOOR_READS`] at most, two middles read for each: what
    /// it costs a refused walk is bounded by what the walk left.
    #[test]
    fn the_look_for_a_floor_reads_each_piece_it_is_left_with_once() {
        // A piece and whether it is a middle. Nothing certifies, and no
        // piece is at its floor.
        type P = (u32, bool);
        let left: Vec<P> = (0..4096).map(|p| (p, false)).collect();
        let reads = core::cell::Cell::new(0_usize);
        let read = |&(p, _): &P| {
            reads.set(reads.get() + 1);
            let clear = -1.0 - f64::from(p.wrapping_mul(2_654_435_761) >> 8);
            super::Reading {
                inner: clear,
                off: None,
                clear,
                width: 1.0,
                halves: [(p, false); 2],
                narrower: true,
            }
        };
        let most = left.len() + 3 * super::FLOOR_READS;
        let middle = |&(p, _): &P| (p, true);
        assert!(!super::leads_to_floor(left, &middle, &read, band()));
        assert_eq!(reads.get(), most);
    }

    /// **A clearance that either of two walks may certify is left open by
    /// the cap of either**, whichever is read first, and by none where both
    /// are at their floor.
    #[test]
    fn a_clearance_two_walks_read_is_left_open_by_the_cap_of_either() {
        let out = allowed(8).ran_out(8);
        let walk = |bound: f64, open| super::Cleared {
            bound,
            open: Box::new(move || open),
        };
        for (a, b, open) in [
            (None, None, None),
            (Some(out), None, Some(8)),
            (None, Some(out), Some(8)),
        ] {
            let both = super::either(walk(-2.0, a), walk(-1.0, b));
            assert_eq!(both.bound, -1.0, "the better bound");
            assert_eq!(left_open(both.open), open);
        }
    }

    /// **A depth is told as the cap only where the parts that settled do
    /// not refuse it.** An edge out of pieces beside one settled too
    /// shallow: no work takes the face deeper than the settled one. Beside
    /// one settled deep, more pieces may.
    #[test]
    fn a_depth_that_a_settled_edge_refuses_is_no_caps() {
        let open = super::Depth {
            deep: 0.0,
            open: Some(allowed(8).ran_out(8)),
            settled: None,
        };
        let shallow = super::Depth::settled(0.0);
        let deep = super::Depth::settled(1.0);
        let told = |depth: super::Depth<f64>| depth.ran_out(band()).map(super::RanOut::allowed);
        assert_eq!(told(open), Some(8), "the edge alone");
        for (a, b) in [(open, shallow), (shallow, open)] {
            assert_eq!(told(a.and(b)), None, "beside a shallow one");
        }
        for (a, b) in [(open, deep), (deep, open)] {
            assert_eq!(told(a.and(b)), Some(8), "beside a deep one");
        }
        assert_eq!(
            told(open.and(deep).less(1.0)),
            None,
            "charged past the settled one"
        );
        assert_eq!(told(shallow), None, "nothing ran out");
    }

    /// **A face's clearance walk finds the floor below the cells it is
    /// left with**, and says the cap only where it finds none. Against the
    /// inside of a tube, a plane that crosses it and one that touches it in
    /// a line can never be cleared, however small the cells, and both are
    /// found out here; one ten `escalate` clear of it can be, by cells that
    /// the budget does not reach.
    #[test]
    fn a_face_that_touches_the_reach_is_at_its_floor_and_a_near_miss_is_not() {
        let line = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        };
        let tube = Bound::Tube {
            axis: line,
            r: 1.0,
            inside: true,
        };
        let plane = |x: f64| geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        };
        let reach = super::Stretch {
            bounds: vec![(super::Role::Band, tube)],
            core: Vec::new(),
            lo: Point3::new(-1.0, -1.0, -1.0),
            hi: Point3::new(1.0, 1.0, 1.0),
            chain: 0,
            sheet: None,
            sides: Vec::new(),
            surface: plane(0.0),
            replaces: Vec::new(),
            confine: None,
            chains: vec![0],
            skip: Vec::new(),
            width: 1.0,
            spine: None,
            strips: Vec::new(),
        };
        let wall = |x: f64| {
            let bounds = ([x, -0.5, -0.5], [x, 0.5, 0.5]);
            let face = plane(x);
            let clear = super::face_bound(&reach, &face, bounds, &|_| None, band());
            (clear.bound > 0.0, left_open(clear.open))
        };
        let e = band().escalate();
        assert_eq!(wall(0.5), (false, None), "crosses");
        assert_eq!(wall(1.0), (false, None), "touches");
        assert_eq!(wall(1.0 + 10.0 * e), (false, Some(4096)), "a near miss");
        assert_eq!(wall(1.5), (true, None), "clear");
    }

    /// **An edge's reading says which of its two stops it met.** A line
    /// `4·escalate` inside a half space certifies in pieces a few
    /// `escalate` long, and a metre of it runs out of pieces first. At
    /// `1.5·escalate` a piece is too fine to halve before it certifies, so
    /// a short line is at its floor, the cap reached or not. Outside the
    /// half space no piece is certified at any width, so that is the floor
    /// too.
    #[test]
    fn an_edge_out_of_pieces_is_told_apart_from_one_at_the_floor() {
        let e = band().escalate();
        let core = [Bound::Affine {
            n: Vec3::new(1.0, 0.0, 0.0),
            d: 0.0,
        }];
        let read = |x: f64, length: f64, size: usize| {
            super::curve_in_core(
                super::Cell::new,
                1.0,
                &|t| Point3::new(x, t, 0.0),
                (0.0, length),
                &core,
                allowed(size),
                band(),
            )
        };
        let stop = |x, length, size| read(x, length, size).map_err(cap_of).map(|d| d.deep);
        assert_eq!(stop(-4.0 * e, 1.0, 64), Err(Some(64)), "the cap");
        assert_eq!(stop(-1.5 * e, 1.5 * e, 64), Err(None), "the floor");
        assert_eq!(stop(-1.5 * e, 1.5 * e, 1), Err(None), "both");
        assert_eq!(stop(0.1, 1.0, 64), Err(None), "outside the core");

        // Tightening: a depth of 0.01 settles in pieces 0.0025 long.
        let depth = |size| read(-0.01, 1.0, size).map(|d| d.open.map(super::RanOut::allowed));
        assert_eq!(depth(4096), Ok(None), "tightened through");
        assert_eq!(depth(130), Ok(Some(130)), "certified, and short of it");
        // 511 cuts make its 512 pieces: the last of them settles it.
        assert_eq!(depth(511), Ok(None), "settled as the pieces ran out");
        assert_eq!(depth(510), Ok(Some(510)), "one piece short");
    }

    /// **A face's inside reading says which of its two stops it met.** The
    /// core is what lies outside a tube of radius 1, whose bound over a
    /// cell is short of the truth by the cell's width; the face lies along
    /// a plane tangent to a wider tube. A metre of it `10·escalate` off
    /// runs out of cells with every point inside; one about `escalate`
    /// across, `1.5·escalate` off, is at its floor, the cap reached or
    /// not; and one that dips into the tube is at its floor.
    #[test]
    fn an_inside_reading_out_of_cells_is_told_apart_from_one_at_the_floor() {
        let e = band().escalate();
        let core = [Bound::Tube {
            axis: geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            },
            r: 1.0,
            inside: false,
        }];
        let stop = |x: f64, half: f64, size: usize| {
            let face = geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(x, 0.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
            };
            let bounds = ([x, -half, -half], [x, half, half]);
            super::inside_bound(
                super::Cell::new,
                &core,
                &face,
                bounds,
                allowed(size),
                band(),
            )
            .map_err(left_open)
        };
        let off = 1.0 + 1.5 * e;
        assert_eq!(stop(1.0 + 10.0 * e, 0.5, 256), Err(Some(256)), "the cap");
        assert_eq!(stop(off, 0.7 * e, 256), Err(None), "the floor");
        assert_eq!(stop(off, 0.7 * e, 1), Err(None), "both");
        assert_eq!(stop(0.9, 0.5, 256), Err(None), "a point in the tube");
        assert!(stop(1.5, 0.1, 256).is_ok(), "well inside the core");
    }

    /// **An in-band clearance is told by how its walk ended**, and so is
    /// one refused past the band: the escalation and the bound at the
    /// floor, the spent work at the cap. A clear one is clear either way.
    #[test]
    #[allow(clippy::expect_used)]
    fn a_clearance_left_open_by_a_cap_is_no_margin_of_the_faces() {
        let at = topo::EntityId::Face(topo::FaceKey::default());
        let chain = geom_brep::Convexity::Convex;
        let out = allowed(8).ran_out(8);
        let sign = |bound: f64, open| {
            let open = Box::new(move || open);
            super::clearance_sign(super::Cleared { bound, open }, at, chain, band())
                .map(|(sign, open)| (sign, left_open(open)))
        };
        let mid = (band().zero() + band().escalate()) / 2.0;
        assert!(matches!(sign(mid, None), Err(BlendError::Escalated { .. })));
        assert!(matches!(
            sign(mid, Some(out)),
            Err(BlendError::ReachSpent { out: o, .. }) if o == out
        ));
        for open in [None, Some(out)] {
            let (clear, _) = sign(1.0, open).expect("clear");
            assert_eq!(clear, geom_core::Sign::Positive);
            // Past the band on the other side, what left it open goes along.
            let (sign, left) = sign(-1.0, open).expect("not in band");
            assert_eq!(sign, geom_core::Sign::Negative);
            assert_eq!(left, open.map(super::RanOut::allowed));
        }
        let told =
            |open| super::uncertified(-1.0, geom_core::Sign::Negative, open, (at, chain), band());
        assert!(matches!(
            told(None),
            BlendError::FaceClearance { bounded: true, .. }
        ));
        assert!(matches!(
            told(Some(out)),
            BlendError::ReachSpent { out: o, .. } if o == out
        ));
    }

    /// **A bound at its floor is told before one that ran out**, whichever
    /// is read first and whatever their margins: no more work would build
    /// the request.
    #[test]
    fn a_request_refused_at_the_floor_and_at_the_cap_says_the_floor() {
        let at = topo::EntityId::Face(topo::FaceKey::default());
        let chain = geom_brep::Convexity::Convex;
        let told = |bound: f64, open| {
            let sign = geom_core::Sign::Negative;
            (
                bound,
                super::uncertified(bound, sign, open, (at, chain), band()),
            )
        };
        for floor_first in [true, false] {
            let mut both = [told(-1.0, None), told(-2.0, Some(allowed(8).ran_out(8)))];
            if !floor_first {
                both.reverse();
            }
            let mut unclear = Unclear::<f64>::new();
            for (margin, refusal) in both {
                unclear.bound(margin, refusal);
            }
            assert!(matches!(
                unclear.verdict().err(),
                Some(BlendError::FaceClearance { bounded: true, .. })
            ));
        }
    }

    /// **The reach's sections are the junctions on two support pairs.**
    /// The slot-on-a-post's top rim meets the post's arcs tangentially at
    /// `(0, ±1)`, two support pairs, and crosses the post's period cut at
    /// `(1, 0, 1)`, two faces of one cylinder record: every junction but
    /// that one is a section. A reach reading faces, or every junction, or
    /// none, reads a different set.
    #[test]
    #[allow(clippy::expect_used)]
    fn the_sections_are_the_junctions_on_two_support_pairs() {
        use super::super::BlendKind;
        use super::super::battery::{BlendRequest, run_battery_for};
        use geom_core::{Band, Tol};
        let t = Tol::witness();
        let body = crate::test_support::slot_on_a_post(t);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let at = |v| topo::readback::vertex_point(&body, v).expect("a live vertex");
        let rim: Vec<topo::EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (u, v) = body.edge_vertices(e).expect("live");
                near(at(u).z, 1.0) && near(at(v).z, 1.0)
            })
            .collect();
        let req = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: crate::blend::Meet::edges(rim),
            size: geom_core::Size::fixture(0.1),
        };
        let band = Band::linear(t).expect("the witness band");
        let verdict = run_battery_for(&req, band, BlendKind::Fillet).expect("the battery passes");
        let mut junctions: Vec<topo::VertexKey> = verdict
            .chains
            .iter()
            .flat_map(|c| c.junctions.iter().map(|j| j.vertex))
            .collect();
        let cut = |v| {
            let p = at(v);
            near(p.x, 1.0) && near(p.y, 0.0)
        };
        assert_eq!(
            junctions.iter().filter(|&&v| cut(v)).count(),
            1,
            "the rim crosses the period cut at one junction"
        );
        junctions.retain(|&v| !cut(v));
        assert!(
            !junctions.is_empty(),
            "the rim has junctions on two support pairs"
        );
        let mut sections =
            super::section_vertices(&body, &verdict.chains).expect("the junctions read");
        sections.sort_unstable();
        junctions.sort_unstable();
        assert_eq!(
            sections, junctions,
            "the sections are the two-pair junctions"
        );
    }
}

#[cfg(test)]
mod same_frame_rows {
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Interval, Point3, Real as _, Sym, UnitVec3};

    use super::{Bound, SheetFn, certified_lo, same_frame};

    fn over_a_box<R>(work: impl FnOnce() -> R) -> R {
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        with_session(budget, work).0
    }

    /// A parameter over `[−0.05, 0.05]`.
    fn param(id: u64) -> Sym<Interval> {
        let over = Interval::from_bounds(-0.05, 0.05);
        Sym::param_over(ParamSymbol::new(id), over, -0.05, 0.05)
    }

    /// The vertical frame at `x`.
    fn frame<T: geom_core::Real>(x: T) -> geom::Line<T> {
        geom::Line {
            origin: Point3::new(x, T::zero(), T::zero()),
            dir: UnitVec3::exact_z(),
        }
    }

    /// **Two sheets through points computed two ways are two frames**,
    /// though their ends agree over a box, so neither band's sheet bounds
    /// are read in the other's sheet; a frame is itself. Red where the
    /// ends alone are compared.
    #[test]
    fn frames_that_share_their_ends_are_told_apart() {
        let same = over_a_box(|| {
            let x = param(0x5a_e0);
            [x, (x + x) - x].map(|u| same_frame(frame(x), frame(u)))
        });
        assert_eq!(same, [true, false]);
    }

    /// **Two refused frames are not one**, nor is one its own copy, at
    /// `f64`, at `Interval` and over a box, whether the coordinate is NaN
    /// or an enclosure that does not certify: the bound read in a sheet
    /// does not read the frame's axis, so it would state a number for a
    /// frame that names nothing. Red where two refusals make a frame, and
    /// where poison alone is a refusal.
    #[test]
    fn two_refused_frames_are_not_one() {
        assert!(!same_frame(frame(f64::NAN), frame(f64::NAN)));
        let past = || Interval::from_bounds(-1.0, 2.0).sqrt();
        assert!(!past().is_poison() && !same_frame(frame(past()), frame(past())));
        let same = over_a_box(|| {
            let nan = Sym::<Interval>::from_f64(-1.0).sqrt();
            let straddling = param(0x5a_e3).sqrt();
            [nan, straddling].map(|none| {
                [none, none + param(0x5a_e4)].map(|x| same_frame(frame(none), frame(x)))
            })
        });
        assert_eq!(same, [[false; 2]; 2]);
    }

    /// **Two axes that move apart over one bracket are two frames.** Read
    /// as one, the bound the second states in its sheet clears a cell of
    /// the first's that holds a point inside the second's patch at a
    /// member: `0.010` stated, `−0.085` there. Red where two frames are one
    /// on one bracket.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn two_axes_moving_apart_over_one_bracket_are_two_frames() {
        fn outside<T: geom_core::Real>(axis: T) -> Bound<T> {
            // Off the cylinder of radius 1 about the axis.
            Bound::Sheet {
                axis: frame(axis),
                f: SheetFn::Line {
                    alpha: T::one(),
                    beta: T::zero(),
                    gamma: -T::one(),
                },
                slack: T::zero(),
            }
        }
        let (same, stated) = over_a_box(|| {
            let (s, t) = (param(0x5a_e1), param(0x5a_e2));
            let cell = [1.01, 1.02, 0.0, 0.01].map(Sym::from_f64);
            (
                same_frame(frame(s), frame(t)),
                certified_lo(outside(t).low_in_sheet(cell).unwrap()),
            )
        });
        // The member s = −0.05, t = 0.05, at a point of the cell.
        let there = outside(0.05).at(Point3::new(-0.05 + 1.015, 0.0, 0.005));
        assert!(
            there < 0.0 && 0.0 < stated,
            "{stated} stated, {there} there"
        );
        assert!(!same);
    }
}
