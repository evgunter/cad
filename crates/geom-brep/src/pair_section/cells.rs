//! **A fitted arc's cells**: where a point of the arc can stand, and so
//! the region a site is read on the arc in and the region two arcs are
//! held apart by ([`apart`]). They are read alike for a spline wall
//! against an implicit partner ([`OneWall`]) and for two spline walls
//! ([`TwoWalls`]); what follows is said of the first.
//!
//! Limb 3 holds the section in the windows of the arc's chart tube one
//! arc, a piece of it in each, each window cut to the wall's knot
//! rectangle (`ssi::one_arc`), and the reading's accounting banks every
//! other cell of the rectangle. So every point of the arc is the wall's
//! image of a chart point in some cut window. A chart cell whose image
//! the partner's form puts wholly past the band holds none of them, nor
//! any site: it is cleared. The arc's cells are the cut windows less
//! their cleared parts ([`Enclosure`]), a node's own box kept whole.
//!
//! Between two walls limb 3 proves the same over a chain of boxes of the
//! two charts together, so a cell is a box of both: every point of the arc
//! in it is a point of each wall over its own sides of the box. A cell
//! over which the two walls' images stand farther apart than the band
//! holds none, and is cleared. **The first wall's sides are halved and the
//! second's follow**: a strip of them whose image stands past the band from
//! the first wall's is trimmed off ([`TwoWalls::trimmed`]). The arc ties the
//! two charts together, so halving each on its own would cut the arc into
//! pairs of pieces that are not one piece, which lie too close to one
//! another to clear.
//!
//! - **The pad** of a cell is the farthest its image stands from the
//!   carrier, read against the whole carrier, and the arc's the widest
//!   of its cells'.
//! - **The first reading** halves each window until a cell's image is no
//!   wider than [`FIRST_CELL_RUNGS`] rungs, [`FIRST_CUTS`] times at most.
//! - **Refinement** ([`apart`]) halves the cells of two arcs that stand
//!   within reach of each other until the section's arcs read apart, or
//!   stops as `geom_core::descent` stops a refining loop.

use geom::NurbsSurface;
use geom_core::descent::{Descent, Stop};
use geom_core::interval::certified_hi;
use geom_core::work::{Allowed, Cap, Counted, Counter};
use geom_core::{Band, Bounds as _, Ends, Interval, Point3, Real};

use super::spline_implicit::Bracketed;
use super::{
    CarriedComponent, CarryError, CarryRefusal, ClassCarrier, ComponentShape, LoopTubeRefusal,
    NoCarrier, PadBox, PadsStop, TubeRun, Winding, farthest, parts, winds, witness_reach,
};
use crate::ssi::enclose::{Box3, NurbsBoxes, UvWindow};
use crate::ssi::exhaust::UvRect;
use crate::ssi::four::Box4;
use crate::ssi::own_frames::OwnFrames;
use crate::ssi::pose::Anchor;
use crate::ssi::{BranchEnd, SsiBranch, SsiTube};

#[cfg(test)]
mod rows;

/// How many rungs wide a cell's image is read at first, at most. A cell
/// that is not cleared holds a point of the wall its enclosure does not
/// put past the band of the partner; that is a point near the section,
/// not on it, and how near is the enclosure's slack. Its farthest point
/// stands within its diagonal of that point, so at one rung wide the
/// first reading's pad is about a rung and a half of the section, plus
/// that slack and half the spacing of the carrier's points
/// ([`SAMPLES_PER_RUNG`]). The carry rows hold it within two rungs as a
/// measurement, not a bound: where the surfaces run nearly tangent the
/// slack is wider, within five on two arcs of two walls 6 mm apart.
const FIRST_CELL_RUNGS: f64 = 1.0;

/// How many times the first reading halves a window, at most, toward
/// cells no wider than [`FIRST_CELL_RUNGS`] rungs. The cleared halves
/// are dropped as they are cut, so the cells kept lie along the arc: a
/// window `2¹²` rungs long is read to the rung.
// work-bound: cap — the cells are wider than more would leave them, for later rounds to halve, and two arcs that a site cannot be told between escalate
const FIRST_CUTS: u32 = 12;

/// How many carrier points a rung of the carrier's length is read
/// against: they stand evenly over the arc's whole span, its ends among
/// them, a quarter rung apart where the carrier's speed is even.
const SAMPLES_PER_RUNG: f64 = 4.0;

/// The fewest and the most carrier points an arc is read against.
const SAMPLES: (usize, usize) = (17, 1025);

/// The strides the walk to the carrier point nearest a box takes, widest
/// first.
// work-bound: unspendable — every stride is taken, and which carrier point the walk ends on turns on them
const SAMPLE_STRIDES: [usize; 4] = [64, 16, 4, 1];

/// **How many rounds make one cycle of [`apart`]'s halvings**: a cell is
/// halved along the chart axis it is longer along (between two walls, of
/// the first wall's chart), so two rounds halve it along both. The stall is
/// read once a cycle: a round that halves along the arcs clears nothing,
/// and says nothing. Read each round it could only speak sooner, and no
/// row turns on it.
// work-bound: unspendable — no loop: how often the stall is read
const CYCLE: u32 = 2;

/// **The work bound of [`apart`]'s refinement, per cell of the section's
/// first reading** (`geom_core::descent`'s cumulative budget, in cells
/// halved over every round and arc). A section whose meeting cells are
/// all kept, round after round, stalls after two idle cycles, four
/// rounds, having halved `1 + 2 + 4 + 8 = 15` times the cells it began
/// with. Sixteen a cell lets that stall speak before the bound, so the
/// bound ends only a refinement that is still narrowing, and it grows
/// with the section: a long arc of many cells is given the rounds a
/// short one is.
// work-bound: cap — the section refuses as `CarryRefusal::PadsMeet`
const REFINE_PER_CELL: usize = 16;

/// **How far round a joint two joined arcs may meet** ([`Joint`]), in
/// widenings of a cell. The arcs run straight through the joint, one each
/// way, so cells that start past it are apart along the axis the section
/// runs most along: by a `√3`-th of this at the least, which has to pass
/// the two widenings and leave room for the cells' own breadth.
///
/// It counts no work. Two cells that meet past it are refined as any two
/// are, and refuse `CarryRefusal::PadsMeet` when that ends
/// ([`REFINE_PER_CELL`]).
const JOINT_REACH: f64 = 8.0;

/// The least [`apart`]'s work bound is, in cells halved: a section of a
/// few cells narrows a round at a time for as long as one of a hundred
/// and twenty-eight does at [`REFINE_PER_CELL`].
// work-bound: cap — the section refuses as `CarryRefusal::PadsMeet`
const REFINE_FLOOR: usize = 1 << 11;

/// The cells after a round of halving, and which of them stay in the scan
/// ([`Enclosure::halved`]).
type Halved<R> = (Vec<Cell<R>>, Vec<usize>);

/// A cell's rectangle and what its image is held in ([`Reader::halves`]).
type Imaged<R> = (R, Box3);

/// One cell of an arc: a rectangle `R` of the walls' charts ([`Walls`])
/// inside a cut window of its tube, an enclosure of its image, the
/// farthest that stands from the carrier, the window it is a part of, and
/// the node whose box it is.
#[derive(Clone, Copy)]
struct Cell<R> {
    rect: R,
    image: Box3,
    pad: f64,
    /// The carrier point its pad was read nearest, by index.
    near: usize,
    window: usize,
    node: Option<usize>,
}

/// `rect` halved along the chart axis it is longer along, measured in
/// `pads` (the tube's, a rung over each axis's chart speed, so in metres
/// at the wall's fastest); `None` where neither axis has a midpoint
/// strictly inside.
fn halves_of(rect: UvRect, pads: (f64, f64)) -> Option<[UvRect; 2]> {
    let ((u0, u1), (v0, v1)) = (rect.u, rect.v);
    let (um, vm) = (geom::mid_param(u0, u1), geom::mid_param(v0, v1));
    let across_u = [(u0, um), (um, u1)].map(|u| UvRect { u, v: rect.v });
    let across_v = [(v0, vm), (vm, v1)].map(|v| UvRect { u: rect.u, v });
    match (u0 < um && um < u1, v0 < vm && vm < v1) {
        (true, true) if (u1 - u0) / pads.0 >= (v1 - v0) / pads.1 => Some(across_u),
        (true, false) => Some(across_u),
        (_, true) => Some(across_v),
        (false, false) => None,
    }
}

/// **The walls a fitted arc's cells are read on**: what a cell is a
/// rectangle of, how it is halved, and what of its image can hold a point
/// of the arc.
pub(super) trait Walls {
    /// A cell's rectangle in the walls' charts.
    type Rect: Copy;

    /// `rect` halved ([`halves_of`]).
    fn halves_of(&self, rect: Self::Rect) -> Option<[Self::Rect; 2]>;

    /// An enclosure of `rect`'s image, met with `within`, an enclosure of
    /// a rectangle holding it. Never cleared.
    fn enclosed(&self, rect: Self::Rect, within: Option<Box3>) -> Result<Box3, CarryError>;

    /// What of `rect` can hold a point of the arc, with its image
    /// ([`Self::enclosed`]); `None` where the image is cleared.
    fn kept(
        &self,
        rect: Self::Rect,
        within: Option<Box3>,
    ) -> Result<Option<Imaged<Self::Rect>>, CarryError>;
}

/// **The distance past which a cell is cleared**: the band's escalation,
/// so that no cell a site can stand in is, and no less than twice the
/// branch's limb-2 bound `hull_sup`. That bound holds the carrier within it
/// of its image on each surface, so the two images stand within twice it of
/// each other, and a cell holding a point of them is never cleared. Limb 2
/// passes within the band's zero, so the second binds only in a band whose
/// `K` is under two.
fn clearing(hull_sup: f64, band: Band) -> f64 {
    band.escalate().max(2.0 * hull_sup)
}

/// One wall against an implicit partner.
pub(super) struct OneWall<'a> {
    boxes: NurbsBoxes<'a, f64>,
    partner: Bracketed<'a>,
    /// With the partner's lift, the distance from the partner past which a
    /// cell is cleared ([`clearing`]).
    past: f64,
    /// The tube's pads along `u` and `v`, in chart units.
    pads: (f64, f64),
}

/// Two spline walls: a cell is a box of the product of their charts. It is
/// cleared where the walls stand farther than [`Self::past`] apart over it
/// ([`OwnFrames::apart`]). Its image is what the first wall's enclosure holds
/// within that distance of the second's.
pub(super) struct TwoWalls<'a> {
    walls: OwnFrames<'a, f64>,
    /// The distance between the walls past which a cell is cleared
    /// ([`clearing`]).
    past: f64,
    /// The tube's pads along the first wall's `u` and `v`, in chart units.
    pads: (f64, f64),
}

/// The share of a side of the second wall's that one trim tries to take
/// off each of its ends ([`TwoWalls::trimmed`]).
const TRIM: f64 = 0.25;

/// How many times a side is tried at most, both its ends each time. The
/// sides a cell starts from are its parent's, already trimmed, so a side
/// has about one halving to follow.
// work-bound: cap — a side is left wider than more would leave it, for the next halving to trim
const TRIMS: u32 = 4;

impl TwoWalls<'_> {
    /// Wall `i`'s enclosure over its own sides of `rect`.
    fn on(&self, i: usize, rect: Box4) -> Result<Box3, CarryError> {
        Ok(self.walls.world(i).rect_box(windows(rect)?[i]))
    }

    /// Whether the walls stand past [`Self::past`] apart over `rect`; a
    /// wall that is not read there clears nothing.
    fn cleared(&self, rect: Box4) -> Result<bool, CarryError> {
        Ok(self.walls.apart(windows(rect)?, self.past) == Some(true))
    }

    /// **`rect` with the second wall's sides trimmed to what can stand near
    /// the first's**: a strip at a side's end that stands past
    /// [`Self::past`] from the first wall over its own sides holds no point
    /// of the arc over this cell, and is taken off.
    fn trimmed(&self, mut rect: Box4) -> Result<Box4, CarryError> {
        for k in [2, 3] {
            for _ in 0..TRIMS {
                let (lo, hi) = rect.0[k];
                let strip = TRIM * (hi - lo);
                let mut cut = |side: (f64, f64), rest: (f64, f64)| {
                    let mut off = rect;
                    off.0[k] = side;
                    // Ends that do not order take nothing off.
                    let trims = side.0 < side.1 && rest.0 < rest.1 && self.cleared(off)?;
                    if trims {
                        rect.0[k] = rest;
                    }
                    Ok::<bool, CarryError>(trims)
                };
                let (low, high) = (lo + strip, hi - strip);
                let at_low = cut((lo, low), (low, hi))?;
                let from = if at_low { low } else { lo };
                let at_high = cut((high, hi), (from, high))?;
                if !(at_low || at_high) {
                    break;
                }
            }
        }
        Ok(rect)
    }
}

/// The two charts' windows of `rect`.
fn windows(rect: Box4) -> Result<[UvWindow; 2], CarryError> {
    let both = rect.window_a().zip(rect.window_b());
    let (a, b) = both.ok_or_else(|| unread(LoopTubeRefusal::NotFinite))?;
    Ok([a, b])
}

impl Walls for TwoWalls<'_> {
    type Rect = Box4;

    /// The first wall's sides halved (the module's `halves_of`).
    fn halves_of(&self, rect: Box4) -> Option<[Box4; 2]> {
        let [u, v, second_u, second_v] = rect.0;
        let halves = halves_of(UvRect { u, v }, self.pads)?;
        Some(halves.map(|half| Box4([half.u, half.v, second_u, second_v])))
    }

    fn enclosed(&self, rect: Box4, within: Option<Box3>) -> Result<Box3, CarryError> {
        let first = self.on(0, rect)?;
        Ok(within.map_or(first, |w| first.meet_enclosure(w)))
    }

    /// `within` is what the second wall left of the first's image over a
    /// box holding this one, so a cell whose image on the first misses it
    /// holds no point of the arc.
    fn kept(&self, rect: Box4, within: Option<Box3>) -> Result<Option<Imaged<Box4>>, CarryError> {
        if self.cleared(rect)? {
            return Ok(None);
        }
        let first = self.on(0, rect)?;
        if within.is_some_and(|w| first.definitely_disjoint(w)) {
            return Ok(None);
        }
        let first = within.map_or(first, |w| first.meet_enclosure(w));
        let rect = self.trimmed(rect)?;
        let second = self.on(1, rect)?.pad(self.past);
        Ok((!first.definitely_disjoint(second)).then(|| (rect, first.meet_enclosure(second))))
    }
}

/// What a cell is imaged, cleared and read by.
struct Reader<W> {
    walls: W,
    samples: Vec<Point3<Interval>>,
    /// The anchor the pair is read about, whose world grid each cell's
    /// image is put on before it is read ([`Reader::cell`]).
    grid: Anchor,
}

fn unread(why: LoopTubeRefusal) -> CarryError {
    CarryError::Refused(CarryRefusal::TubeUnread(why))
}

impl OneWall<'_> {
    /// Whether the partner's form, in metres over `image`, lies wholly
    /// past [`Self::past`]: no point of `image` stands within that of the
    /// partner. The form's own `f` is read, the distance
    /// padded by its lift (`ImplicitForm::plus_lift`'s rule for a
    /// distance). A refused enclosure, or a lift that is no number,
    /// clears nothing.
    fn clears(&self, image: Box3) -> bool {
        let form = self.partner.form;
        let q = form.framed(image);
        let metres = form.floor_metres(form.value(q), q);
        let cut = self.past + certified_hi(form.lift().abs());
        metres.ends().is_some_and(|m| m.lo() > cut || m.hi() < -cut)
    }

    /// [`Self::enclosed`] for a reader that decides on it: read on the
    /// wall's first-order box where `decides` takes that reading
    /// ([`NurbsBoxes::rect_box_unless`]).
    fn enclosed_unless(
        &self,
        rect: UvRect,
        within: Option<Box3>,
        decides: impl Fn(Box3) -> bool,
    ) -> Result<Box3, CarryError> {
        let uv = rect
            .window()
            .ok_or_else(|| unread(LoopTubeRefusal::NotFinite))?;
        let held = |b: Box3| within.map_or(b, |w| b.meet_enclosure(w));
        Ok(held(self.boxes.rect_box_unless(uv, |b| decides(held(b)))))
    }
}

impl Walls for OneWall<'_> {
    type Rect = UvRect;

    fn halves_of(&self, rect: UvRect) -> Option<[UvRect; 2]> {
        halves_of(rect, self.pads)
    }

    fn enclosed(&self, rect: UvRect, within: Option<Box3>) -> Result<Box3, CarryError> {
        self.enclosed_unless(rect, within, |_| false)
    }

    fn kept(
        &self,
        rect: UvRect,
        within: Option<Box3>,
    ) -> Result<Option<Imaged<UvRect>>, CarryError> {
        let image = self.enclosed_unless(rect, within, |b| self.clears(b))?;
        Ok((!self.clears(image)).then_some((rect, image)))
    }
}

impl<W: Walls> Reader<W> {
    /// The reader of the branch `b`'s cells on `walls`, about `grid`, its
    /// tube's rung `rung`, with the witness `carrier(mid)` as an enclosure: the carrier's points stand
    /// evenly over the branch's span,
    /// [`SAMPLES_PER_RUNG`] a rung of the control polygon's length, which
    /// is no shorter than the carrier.
    fn new(
        b: &SsiBranch,
        carrier: &geom::NurbsCurve3<f64>,
        (walls, grid): (W, Anchor),
        rung: f64,
    ) -> (Self, Point3<Interval>) {
        // from_f64: concrete — a parameter of an f64 carrier, held exactly
        let lift = Interval::from_f64;
        let lifted = geom_core::scalar_map::Included::included::<Interval>(carrier);
        let length: f64 = carrier
            .control()
            .windows(2)
            .map(|p| (p[1] - p[0]).norm())
            .sum();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count =
            ((SAMPLES_PER_RUNG * length / rung).ceil() as usize + 1).clamp(SAMPLES.0, SAMPLES.1);
        let samples = (0..count)
            .map(|k| {
                let t = if k + 1 == count {
                    b.params().1
                } else {
                    #[allow(clippy::cast_precision_loss)]
                    let share = k as f64 / (count - 1) as f64;
                    b.params().0 + (b.params().1 - b.params().0) * share
                };
                lifted.eval(lift(t))
            })
            .collect();
        let reader = Self {
            walls,
            samples,
            grid,
        };
        let witness = lifted.eval(lift(geom::mid_param(b.params().0, b.params().1)));
        (reader, witness)
    }

    /// A carrier point near `b` in the farthest-point sense, by index,
    /// and how far `b` reaches from it: walked from the `hint`th while a
    /// neighbour at a stride reads nearer. Any carrier point bounds the
    /// reach, so the walk's end need not be the nearest. `NaN` where the
    /// hint does not read.
    fn nearest(&self, b: Box3, hint: usize) -> (usize, f64) {
        let last = self.samples.len() - 1;
        let far = |k: usize| farthest(b, self.samples[k]);
        let mut best = (hint.min(last), far(hint.min(last)));
        for stride in SAMPLE_STRIDES {
            loop {
                let from = best.0;
                let sides = [
                    from.checked_sub(stride),
                    Some(from + stride).filter(|&k| k <= last),
                ];
                for k in sides.into_iter().flatten() {
                    let f = far(k);
                    if f < best.1 {
                        best = (k, f);
                    }
                }
                if best.0 == from {
                    break;
                }
            }
        }
        best
    }

    /// The cell of `rect` imaged in `image`, a part of `window`. Its pad
    /// is **the farthest `image` stands from the carrier**, in metres:
    /// the image is halved into parts (`pair_section::parts`), and a
    /// part's every point is no farther from the carrier than from any
    /// one carrier point, here one walked to from the `hint`th.
    fn cell(
        &self,
        (rect, image): (W::Rect, Box3),
        hint: usize,
        window: usize,
        node: Option<usize>,
    ) -> Result<Cell<W::Rect>, CarryError> {
        // The image on the world's grid about the anchor, before its pad
        // is read (`ssi::pose`, the write-back rule).
        let image = self
            .grid
            .snapped_box(image)
            .ok_or_else(|| unread(LoopTubeRefusal::OffAnchor))?;
        let (near, _) = self.nearest(image, hint);
        let pad = parts(image).into_iter().try_fold(0.0f64, |acc, part| {
            let far = self.nearest(part, near).1;
            if far.is_finite() {
                Ok(acc.max(far))
            } else {
                Err(unread(LoopTubeRefusal::of(part, &self.samples)))
            }
        })?;
        Ok(Cell {
            rect,
            image,
            pad,
            near,
            window,
            node,
        })
    }

    /// `rect`'s halves ([`halves_of`]), each with its image, the cleared
    /// ones dropped; `None` where it has none.
    fn halves(
        &self,
        (rect, image): Imaged<W::Rect>,
    ) -> Result<Option<Vec<Imaged<W::Rect>>>, CarryError> {
        let Some(cut) = self.walls.halves_of(rect) else {
            return Ok(None);
        };
        let mut out = Vec::with_capacity(2);
        for r in cut {
            out.extend(self.walls.kept(r, Some(image))?);
        }
        Ok(Some(out))
    }
}

/// **A fitted arc's cells** (module docs), with what reads them.
pub(super) struct Enclosure<W: Walls> {
    reader: Reader<W>,
    /// The witness `carrier(mid)`, enclosed.
    witness: Point3<Interval>,
    /// Each window's parameter range on the carrier (a run of its
    /// spans, [`crate::ssi::certify::chart_tube`]), in the windows' order.
    spans: Vec<(f64, f64)>,
    /// Which windows are a node's box.
    node_windows: Vec<bool>,
    /// The cells, in their windows' order.
    cells: Vec<Cell<W::Rect>>,
    /// The nodes the arc's ends stand at, start first.
    ends: [Option<usize>; 2],
    hull_sup: f64,
    /// The witness's parameter.
    at: f64,
}

impl<'a> Enclosure<OneWall<'a>> {
    /// [`Self::first_on`] at the world's anchor.
    #[cfg(test)]
    pub(super) fn first(
        b: &SsiBranch,
        net: &'a NurbsSurface<f64>,
        partner: Bracketed<'a>,
        ends: [Option<usize>; 2],
        band: Band,
    ) -> Result<Self, CarryError> {
        Self::first_on(b, (net, Anchor::WORLD), partner, ends, band)
    }

    /// **The first reading of the branch `b`'s cells** on the wall `net`,
    /// read about `grid`, against `partner`, its ends at the section's nodes `ends` (start
    /// first): each window of its certificate's chart tube
    /// (`ssi::certify::chart_tube`) cut to the knot rectangle and halved
    /// to cells no wider than [`FIRST_CELL_RUNGS`] rungs, the cleared
    /// ones dropped; each cell's image is put on the world's grid about
    /// `grid` before it is read. A node's box is one cell, never cleared.
    ///
    /// # Errors
    ///
    /// A desync where the certificate is not a chart tube, the branch
    /// carries no wall pcurve, its carrier is not a spline, its node
    /// ends are not its certificate's, or a window lies off the knot
    /// rectangle; [`CarryRefusal::TubeUnread`] where the windows or a
    /// cell do not read; [`LoopTubeRefusal::OffAnchor`] where a cell's
    /// image lies outside the anchor's reach.
    pub(super) fn first_on(
        b: &SsiBranch,
        (net, grid): (&'a NurbsSurface<f64>, Anchor),
        partner: Bracketed<'a>,
        ends: [Option<usize>; 2],
        band: Band,
    ) -> Result<Self, CarryError> {
        let (
            SsiTube::Chart {
                pad_u,
                pad_v,
                rung,
                nodes,
                layout,
            },
            Some(pcurve),
        ) = (b.certificate().tube, b.pcurve_b.as_ref())
        else {
            return Err(CarryError::Desync(
                "a spline × implicit branch holds no chart tube on the wall's pcurve",
            ));
        };
        // The clamped net the certificate was taken on: a loop's is its
        // base opening.
        let carrier = &*b.locus().net();
        // The listing's node ends and the certificate's are one fact, read
        // twice: the branch's tips, and the node boxes limb 3 proved.
        if [0, 1]
            .iter()
            .any(|&e| ends[e].is_some() != nodes[e].is_some())
        {
            return Err(CarryError::Desync(
                "a spline × implicit arc's node ends are not its certificate's node boxes",
            ));
        }
        let windows = crate::ssi::certify::chart_tube(pcurve, (pad_u, pad_v), nodes, layout)
            .ok_or_else(|| unread(LoopTubeRefusal::Uncertified))?;
        let walls = OneWall {
            boxes: NurbsBoxes::new(net),
            partner,
            past: clearing(b.certificate().hull_sup, band),
            pads: (pad_u, pad_v),
        };
        let domain = walls.boxes.domain();
        let windows = windows
            .iter()
            .map(|w| Window {
                rect: crate::ssi::one_arc::meet(w.rect, domain),
                ends: w.ends,
                mid: w.mid,
                node: w.node,
            })
            .collect::<Vec<_>>();
        Self::over(b, carrier, (walls, grid), &windows, rung, ends)
    }
}

/// One window of a tube, cut to the walls' rectangles: `None` where it
/// lies off them.
struct Window<R> {
    rect: Option<R>,
    ends: (f64, f64),
    mid: f64,
    node: bool,
}

impl<'a> Enclosure<TwoWalls<'a>> {
    /// **The first reading of a spline pair's branch's cells**, `na` and
    /// `nb` the walls it was fitted on, about the anchor `grid`: the boxes
    /// of its two-chart tube ([`crate::ssi::certify::pair_tube_windows`])
    /// cut to the two knot rectangles. No such branch ends at a node.
    ///
    /// # Errors
    ///
    /// [`CarryError::Desync`] for a branch with no two-chart tube, or one
    /// whose box lies off the walls; [`CarryRefusal::TubeUnread`] where the
    /// tube or a cell's image does not read.
    pub(super) fn first_two(
        b: &SsiBranch,
        (na, nb): (&'a NurbsSurface<f64>, &'a NurbsSurface<f64>),
        grid: Anchor,
        band: Band,
    ) -> Result<Self, CarryError> {
        let (SsiTube::TwoChart { rung, pad_a, pad_b }, Some(pa), Some(pb)) = (
            b.certificate().tube,
            b.pcurve_a.as_ref(),
            b.pcurve_b.as_ref(),
        ) else {
            return Err(CarryError::Desync(
                "a spline pair's branch holds no two-chart tube on its two pcurves",
            ));
        };
        let carrier = &*b.locus().net();
        let domain = Box4::of_charts(na, nb);
        let windows = crate::ssi::certify::pair_tube_windows((pa, pb), (pad_a, pad_b))
            .ok_or_else(|| unread(LoopTubeRefusal::Uncertified))?
            .into_iter()
            .map(|(rect, ends)| Window {
                rect: rect.meet(domain),
                ends,
                mid: geom::mid_param(ends.0, ends.1),
                node: false,
            })
            .collect::<Vec<_>>();
        let walls = TwoWalls {
            walls: OwnFrames::of([na, nb].map(NurbsBoxes::new)),
            past: clearing(b.certificate().hull_sup, band),
            pads: pad_a,
        };
        Self::over(b, carrier, (walls, grid), &windows, rung, [None, None])
    }
}

impl<W: Walls> Enclosure<W> {
    /// The first reading over `windows`, each already cut to the walls'
    /// rectangles.
    fn over(
        b: &SsiBranch,
        carrier: &geom::NurbsCurve3<f64>,
        (walls, grid): (W, Anchor),
        windows: &[Window<W::Rect>],
        rung: f64,
        ends: [Option<usize>; 2],
    ) -> Result<Self, CarryError> {
        let (reader, witness) = Reader::new(b, carrier, (walls, grid), rung);
        let last_sample = reader.samples.len() - 1;
        let last = windows.len() - 1;
        let mut cells = Vec::new();
        for (k, w) in windows.iter().enumerate() {
            let whole = w.rect.ok_or(CarryError::Desync(
                "a window of a certified tube lies off its walls' knot rectangles",
            ))?;
            // The carrier point at the middle of the window's parameter range.
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                clippy::cast_precision_loss
            )]
            let hint = (((w.mid - b.params().0) / (b.params().1 - b.params().0)).clamp(0.0, 1.0)
                * last_sample as f64) as usize;
            if w.node {
                let node = match k {
                    0 => ends[0],
                    _ if k == last => ends[1],
                    _ => None,
                };
                let image = reader.walls.enclosed(whole, None)?;
                cells.push(reader.cell((whole, image), hint, k, node)?);
                continue;
            }
            let Some(kept) = reader.walls.kept(whole, None)? else {
                continue;
            };
            let mut open = vec![(kept, 0u32)];
            while let Some((cell, depth)) = open.pop() {
                // A cell no wider than `FIRST_CELL_RUNGS` rungs, or one
                // cut as often as a window is, is read as it stands.
                let narrow = cell.1.width().partial_cmp(&(FIRST_CELL_RUNGS * rung))
                    != Some(core::cmp::Ordering::Greater);
                let halves = if narrow || depth == FIRST_CUTS {
                    None
                } else {
                    reader.halves(cell)?
                };
                match halves {
                    Some(halves) => open.extend(halves.into_iter().map(|h| (h, depth + 1))),
                    None => cells.push(reader.cell(cell, hint, k, None)?),
                }
            }
        }
        Ok(Self {
            reader,
            witness,
            spans: windows.iter().map(|w| w.ends).collect(),
            node_windows: windows.iter().map(|w| w.node).collect(),
            cells,
            ends,
            hull_sup: b.certificate().hull_sup,
            at: geom::mid_param(b.params().0, b.params().1),
        })
    }

    /// Whether `c` can be halved: it is no node's box, kept whole, and
    /// its rectangle has a midpoint strictly inside along an axis.
    fn halves(&self, c: &Cell<W::Rect>) -> bool {
        c.node.is_none() && self.reader.walls.halves_of(c.rect).is_some()
    }

    /// The cells with those marked in `meets` that can be halved halved,
    /// the cleared halves dropped; beside them the indices of the halves
    /// and of the cells marked in `near`, which stay in the next round's
    /// scan whether or not they were halved.
    fn halved(&self, meets: &[bool], near: &[bool]) -> Result<Halved<W::Rect>, CarryError> {
        let mut cells = Vec::with_capacity(self.cells.len() + meets.len());
        let mut active = Vec::new();
        for (k, c) in self.cells.iter().enumerate() {
            let halves = if meets[k] && self.halves(c) {
                self.reader.halves((c.rect, c.image))?
            } else {
                None
            };
            match halves {
                Some(halves) => {
                    for half in halves {
                        active.push(cells.len());
                        cells.push(self.reader.cell(half, c.near, c.window, c.node)?);
                    }
                }
                None => {
                    if near[k] {
                        active.push(cells.len());
                    }
                    cells.push(*c);
                }
            }
        }
        Ok((cells, active))
    }

    /// A cell's pad as a site reads it: the farthest its image stands
    /// from the carrier, and no less than the carrier's limb-2 bound, so
    /// the carrier lies within it of each surface too
    /// ([`CarriedComponent::pad`], closeness).
    fn site_pad(&self, c: &Cell<W::Rect>) -> f64 {
        c.pad.max(self.hull_sup)
    }

    /// **The component the arc carries** (`ClassCarrier::Fitted`): the
    /// branch's certified carrier over its span, its certificate, its
    /// witness `carrier(mid)`, its cells as the boxes a site is read in
    /// ([`CarriedComponent::boxes`]) and, hulled window by window, the
    /// runs its foot is read over ([`CarriedComponent::runs`]), its pad
    /// the widest of theirs, and its reach: the farthest the cells of a
    /// window whose span holds the witness's parameter stand from the
    /// witness, the least over such windows (`pair_section::witness_reach`).
    /// What it winds about is `winding`'s, read over its windows.
    ///
    /// # Errors
    ///
    /// A desync where a window not a node's box holds no cell, though
    /// limb 3 puts a piece of the arc in it, or where no window's
    /// parameter range holds the witness; [`CarryRefusal::PadShort`] where the limb-2
    /// bound is no number; [`CarryRefusal::TubeUnread`] where the
    /// witness or a cell's image does not read.
    fn carried_with(
        &self,
        b: &SsiBranch,
        shape: ComponentShape,
        winding: impl Fn(&Self, &[Vec<Box3>]) -> Result<[bool; 2], CarryError>,
    ) -> Result<CarriedComponent<f64>, CarryError> {
        let of_window = |k: usize| -> Vec<Box3> {
            self.cells
                .iter()
                .filter(|c| c.window == k)
                .map(|c| c.image)
                .collect()
        };
        let windows: Vec<Vec<Box3>> = (0..self.spans.len()).map(of_window).collect();
        if windows
            .iter()
            .zip(&self.node_windows)
            .any(|(cells, &node)| cells.is_empty() && !node)
        {
            return Err(CarryError::Desync(
                "every cell of a window of an arc's tube is cleared",
            ));
        }
        let pad = self
            .cells
            .iter()
            .map(|c| self.site_pad(c))
            .fold(0.0, f64::max);
        if self.hull_sup.is_nan() {
            return Err(CarryError::Refused(CarryRefusal::PadShort {
                pad,
                hull_sup: self.hull_sup,
            }));
        }
        let holding: Vec<&[Box3]> = (0..self.spans.len())
            .filter(|&k| self.spans[k].0 <= self.at && self.at <= self.spans[k].1)
            .map(|k| windows[k].as_slice())
            .collect();
        let reach = witness_reach(self.witness, &holding)?;
        let winds = winding(self, &windows)?;
        let not_finite = || unread(LoopTubeRefusal::NotFinite);
        let boxes = self
            .cells
            .iter()
            .map(|c| PadBox::of(c.image, self.site_pad(c), c.node).ok_or_else(not_finite))
            .collect::<Result<Vec<_>, CarryError>>()?;
        // Each window's cells hulled, with the carrier's span over the
        // window: where on the carrier a site in them lies.
        let runs = windows
            .iter()
            .zip(&self.spans)
            .filter_map(|(cells, &span)| {
                let hull = cells.iter().copied().reduce(Box3::hull)?;
                Some(TubeRun::of(hull, span).ok_or_else(not_finite))
            })
            .collect::<Result<Vec<_>, CarryError>>()?;
        Ok(CarriedComponent {
            line: None,
            carrier: crate::StatedCurve::new(b.carrier().clone()),
            span: b.params(),
            shape,
            certificate: Some(b.locus().clone()),
            winds,
            pad,
            reach,
            witness: b.witness,
            boxes,
            runs,
        })
    }
}

impl Enclosure<TwoWalls<'_>> {
    /// [`Self::carried_with`], winding about neither wall: a loop is
    /// closed in both charts, so its image on each wall is a circuit of
    /// the wall's rectangle, which bounds there.
    pub(super) fn carried(
        &self,
        b: &SsiBranch,
        shape: ComponentShape,
    ) -> Result<CarriedComponent<f64>, CarryError> {
        self.carried_with(b, shape, |_, _| Ok([false, false]))
    }
}

impl Enclosure<OneWall<'_>> {
    /// [`Self::carried_with`], a loop's winding about the partner read
    /// over its windows ([`Self::winding`]); an open arc claims none. A
    /// loop winds about the wall where it is a ring ([`BranchEnd::Ring`]),
    /// whose image runs once across a channel the wall closes in, and
    /// about nothing where it closes inside the wall's rectangle, which is
    /// simply connected.
    pub(super) fn carried(
        &self,
        b: &SsiBranch,
        shape: ComponentShape,
        partner_first: bool,
    ) -> Result<CarriedComponent<f64>, CarryError> {
        self.carried_with(b, shape, |e, windows| {
            let about = shape == ComponentShape::Loop && e.winding(b, windows)?.essential();
            let round = matches!(b.end, BranchEnd::Ring { .. });
            Ok(if partner_first {
                [about, round]
            } else {
                [round, about]
            })
        })
    }

    /// **How the loop `b` winds about the partner**
    /// (`pair_section::winds`), read over its `windows`' cells, each
    /// window's hulled and widened by the carrier's limb-2 bound. Limb 3
    /// puts one connected piece of the section in each window,
    /// neighbours' sharing a point, which the cells hold. The carrier's
    /// wall image over the window's span lies in them too, since no cell
    /// that holds a point of it is cleared ([`OneWall::past`]), and the
    /// carrier stands within the limb-2 bound of its image. So
    /// each piece's box holds the section's piece and the carrier's
    /// stretch both, as a marched loop's narrow chain does. No box here is
    /// proved a graph over an axis, so none is read as a gate.
    ///
    /// The cells are the piece's parts as well: limb 3 proves the widest
    /// tube it can, which round a slim partner is half the partner's own
    /// radius wide, and a window's hull there reaches an axis that its cells
    /// pass on one side.
    ///
    /// # Errors
    ///
    /// [`CarryRefusal::Winds`].
    fn winding(&self, b: &SsiBranch, windows: &[Vec<Box3>]) -> Result<Winding, CarryError> {
        let padded = |cells: &Vec<Box3>| cells.iter().map(|c| c.pad(self.hull_sup)).collect();
        let (pieces, parts): (Vec<winds::Piece>, Vec<Vec<Box3>>) = windows
            .iter()
            .map(padded)
            .zip(&self.spans)
            .filter_map(|(parts, &span): (Vec<Box3>, _)| {
                let hull = parts.iter().copied().reduce(Box3::hull)?;
                Some(((hull, None, span), parts))
            })
            .unzip();
        winds::winding(
            self.reader.walls.partner.surface,
            b.carrier(),
            b.params(),
            &pieces,
            &parts,
        )
        .map_err(|why| CarryError::Refused(CarryRefusal::Winds(why)))
    }
}

/// Whether the enclosures `a` and `b`, each widened by `by` along every
/// axis, share no point: along some axis the one's widened end falls
/// short of the other's. It is the complement of two boxes both holding
/// one site (`pair_section::box_holds`, the same sums), so cells apart
/// by it are read apart. A refused enclosure is apart from nothing.
fn widened_apart(a: Box3, b: Box3, by: f64) -> bool {
    let apart = |s: Interval, t: Interval| {
        s.ends()
            .zip(t.ends())
            .is_some_and(|(s, t)| s.hi() + by < t.lo() - by || t.hi() + by < s.lo() - by)
    };
    apart(a.x, b.x) || apart(a.y, b.y) || apart(a.z, b.z)
}

/// Whether every site both `a` and `b` hold, each widened by `by`, lies in
/// `within`. A refused enclosure holds any site.
fn share_only_in(a: Box3, b: Box3, by: f64, within: Box3) -> bool {
    let held = |s: Interval, t: Interval, w: Interval| match (s.ends(), t.ends(), w.ends()) {
        (Some(s), Some(t), Some(w)) => {
            s.lo().max(t.lo()) - by >= w.lo() && s.hi().min(t.hi()) + by <= w.hi()
        }
        _ => false,
    };
    held(a.x, b.x, within.x) && held(a.y, b.y, within.y) && held(a.z, b.z, within.z)
}

/// How far `a` and `b` stand apart along the axis they stand farthest
/// apart on, zero where they share a point; `NaN` where either is
/// refused.
fn axis_gap(a: Box3, b: Box3) -> f64 {
    let gap = |s: Interval, t: Interval| {
        s.ends().zip(t.ends()).map_or(f64::NAN, |(s, t)| {
            (s.lo() - t.hi()).max(t.lo() - s.hi()).max(0.0)
        })
    };
    [gap(a.x, b.x), gap(a.y, b.y), gap(a.z, b.z)]
        .into_iter()
        .fold(0.0, |acc, g| if g.is_nan() { g } else { acc.max(g) })
}

/// How two cells of two arcs stand to each other.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stand {
    /// Widened by the band's escalation, they share no point.
    Apart,
    /// They share one, and one of them meets the box of a node both arcs
    /// end at.
    AtNode,
    /// They share one, standing this far apart along the axis they stand
    /// farthest apart on, in metres: `NaN` where a box is refused, which
    /// holds nothing apart.
    Meet(f64),
}

/// How the cells imaged in `a` and `b` stand, each widened by `by` (the
/// band's escalation, as a site's read widens them), `node_boxes` the
/// boxes of the nodes both their arcs end at.
pub(super) fn stand(a: Box3, b: Box3, node_boxes: &[Box3], by: f64) -> Stand {
    if widened_apart(a, b, by) {
        return Stand::Apart;
    }
    if [a, b]
        .iter()
        .any(|&r| node_boxes.iter().any(|&n| !widened_apart(r, n, 0.0)))
    {
        return Stand::AtNode;
    }
    Stand::Meet(axis_gap(a, b))
}

/// **A listed component as the carry reads it**: a fitted arc's cells,
/// or their refusal, or why the component has no carrier.
pub(super) enum Listed<W: Walls> {
    /// An arc to mint, or a loop.
    Arc(Result<Box<Enclosure<W>>, CarryError>),
    /// A component that carries none.
    Bare(NoCarrier),
}

impl<W: Walls> Listed<W> {
    /// An arc with its first reading, or that reading's refusal.
    pub(super) fn arc(first: Result<Enclosure<W>, CarryError>) -> Self {
        Self::Arc(first.map(Box::new))
    }

    /// **What the listed component carries**: why it has no carrier, or
    /// what `carry` makes of its cells, refused where they did not read or
    /// where `meet` says the arc was not held apart ([`apart`]).
    pub(super) fn carrier(
        self,
        meet: Option<CarryRefusal>,
        carry: impl FnOnce(&Enclosure<W>) -> Result<CarriedComponent<f64>, CarryError>,
    ) -> ClassCarrier<f64> {
        let arc = match self {
            Self::Bare(why) => return ClassCarrier::Unminted(why),
            Self::Arc(arc) => arc,
        };
        ClassCarrier::Fitted(Box::new(arc.and_then(|cells| match meet {
            Some(refusal) => Err(CarryError::Refused(refusal)),
            None => carry(&cells),
        })))
    }

    /// The arc's cells, where it is an arc whose cells read.
    fn cells(&self) -> Option<&Enclosure<W>> {
        match self {
            Self::Arc(Ok(e)) => Some(e.as_ref()),
            _ => None,
        }
    }
}

/// **Where two arcs are one section's**, on the seam of a closed wall
/// ([`super::SectionJoint`]): the listed components, the lesser first, and
/// a box round the point. The two may meet inside it, and nowhere else.
pub(super) struct Joint {
    arcs: (usize, usize),
    at: Box3,
}

impl Joint {
    /// The joint of two arcs; `None` of a section point that joins no two,
    /// where the arcs are held apart as any are.
    pub(super) fn of(joint: &super::SectionJoint<f64>, band: Band) -> Option<Self> {
        let [(i, _), (j, _)] = joint.joined.as_ref().ok()?.ends;
        let reach = JOINT_REACH * band.escalate();
        (i != j).then(|| Self {
            arcs: (i.min(j), i.max(j)),
            at: Box3::around(joint.point, reach),
        })
    }
}

/// An arc's cells ordered along `x`, so that a cell of another arc is
/// stood only against those not already apart from it along `x`.
struct Swept {
    /// The cells, by index, in the order of their images' least `x`.
    order: Vec<usize>,
    /// Each one's least `x`, in that order: empty where an image is
    /// refused, and every cell is then stood against.
    least: Vec<f64>,
    /// The widest image along `x`.
    widest: f64,
}

impl Swept {
    fn along_x<W: Walls>(e: &Enclosure<W>, order: Vec<usize>) -> Self {
        let read: Option<Vec<(usize, Ends)>> = order
            .iter()
            .map(|&k| Some((k, e.cells[k].image.x.ends()?)))
            .collect();
        let Some(mut read) = read else {
            return Self {
                order,
                least: Vec::new(),
                widest: 0.0,
            };
        };
        read.sort_by(|(_, p), (_, q)| p.lo().total_cmp(&q.lo()));
        Self {
            order: read.iter().map(|&(k, _)| k).collect(),
            least: read.iter().map(|(_, x)| x.lo()).collect(),
            widest: read.iter().map(|(_, x)| x.width()).fold(0.0, f64::max),
        }
    }

    /// The cells that may share a point with `c`, each widened by `by`:
    /// all but those whose image ends short of `c`'s along `x`, or
    /// starts past it, by more than twice `by` and a margin for the
    /// sums' rounding. [`stand`] decides each.
    fn near(&self, c: Box3, by: f64) -> &[usize] {
        let Some(x) = c.x.ends().filter(|_| !self.least.is_empty()) else {
            return &self.order;
        };
        let reach = 2.0 * by * (1.0 + 1e-9) + 1e-9 * x.mag();
        let from = x.lo() - self.widest - reach;
        let to = x.hi() + reach;
        let lo = self.least.partition_point(|&x| x < from);
        let hi = self.least.partition_point(|&x| x <= to);
        &self.order[lo..hi]
    }
}

/// One round's scan of the section's active cells.
struct Scan {
    /// Per arc and cell: within reach of another arc's cell, at a shared
    /// node or not.
    near: Vec<Vec<bool>>,
    /// Per arc and cell: meeting another arc's cell.
    meets: Vec<Vec<bool>>,
    /// Each arc's nearest meeting: the gap, and the two cells' pads.
    worst: Vec<Option<(f64, [f64; 2])>>,
}

impl Scan {
    /// How every two arcs' `active` cells stand, each widened by `by`.
    fn of<W: Walls>(arcs: &[Listed<W>], joints: &[Joint], active: &[Vec<usize>], by: f64) -> Self {
        let flags = || -> Vec<Vec<bool>> {
            arcs.iter()
                .map(|a| vec![false; a.cells().map_or(0, |e| e.cells.len())])
                .collect()
        };
        let (mut near, mut meets) = (flags(), flags());
        let mut worst: Vec<Option<(f64, [f64; 2])>> = vec![None; arcs.len()];
        for (i, a) in arcs.iter().enumerate() {
            let Some(a) = a.cells() else { continue };
            for (j, b) in arcs.iter().enumerate().skip(i + 1) {
                let Some(b) = b.cells() else { continue };
                let shared =
                    |n: Option<usize>| n.is_some() && a.ends.contains(&n) && b.ends.contains(&n);
                // The boxes of the nodes both arcs end at: a cell meeting
                // one is the node's, where the two arcs meet.
                let node_boxes: Vec<Box3> = a
                    .cells
                    .iter()
                    .chain(&b.cells)
                    .filter(|c| shared(c.node))
                    .map(|c| c.image)
                    .collect();
                let at_joint = |a: Box3, b: Box3| {
                    joints
                        .iter()
                        .any(|joint| joint.arcs == (i, j) && share_only_in(a, b, by, joint.at))
                };
                // Only a cell within the reach of the other arc's cells'
                // hull can stand within it of one of them.
                let hull = |e: &Enclosure<W>, live: &[usize]| {
                    live.iter().map(|&k| e.cells[k].image).reduce(Box3::hull)
                };
                let (Some(hull_a), Some(hull_b)) = (hull(a, &active[i]), hull(b, &active[j]))
                else {
                    continue;
                };
                let within = |e: &Enclosure<W>, live: &[usize], other: Box3| -> Vec<usize> {
                    live.iter()
                        .copied()
                        .filter(|&k| !widened_apart(e.cells[k].image, other, by))
                        .collect()
                };
                let live_a = within(a, &active[i], hull_b);
                let live_b = Swept::along_x(b, within(b, &active[j], hull_a));
                for &ka in &live_a {
                    let ca = &a.cells[ka];
                    for &kb in live_b.near(ca.image, by) {
                        let cb = &b.cells[kb];
                        let gap = match stand(ca.image, cb.image, &node_boxes, by) {
                            Stand::Apart => continue,
                            Stand::AtNode => None,
                            Stand::Meet(_) if at_joint(ca.image, cb.image) => None,
                            Stand::Meet(gap) => Some(gap),
                        };
                        near[i][ka] = true;
                        near[j][kb] = true;
                        let Some(gap) = gap else { continue };
                        meets[i][ka] = true;
                        meets[j][kb] = true;
                        let pads = [a.site_pad(ca), b.site_pad(cb)];
                        for k in [i, j] {
                            if worst[k].is_none_or(|(g, _)| {
                                gap.partial_cmp(&g) != Some(core::cmp::Ordering::Greater)
                            }) {
                                worst[k] = Some((gap, pads));
                            }
                        }
                    }
                }
            }
        }
        Self { near, meets, worst }
    }

    /// How many meeting cells can be halved.
    fn halvable<W: Walls>(&self, arcs: &[Listed<W>]) -> usize {
        arcs.iter()
            .zip(&self.meets)
            .filter_map(|(a, m)| Some((a.cells()?, m)))
            .map(|(a, m)| {
                a.cells
                    .iter()
                    .zip(m)
                    .filter(|&(c, &m)| m && a.halves(c))
                    .count()
            })
            .sum()
    }
}

/// [`apart_but_at`], of a section with no joint.
pub(super) fn apart<W: Walls>(arcs: &mut [Listed<W>], band: Band) -> Vec<Option<CarryRefusal>> {
    apart_but_at(arcs, &[], band)
}

/// **The section's arcs held apart, cell by cell, or carrying neither**
/// ([`CarryRefusal::PadsMeet`], per component, `None` for one that
/// stands apart or is no arc). A site is read on an arc where it stands
/// in one of the arc's cells, each widened by the band's escalation
/// along every axis ([`CarriedComponent::reads`]). A point read on two
/// arcs that share no node is a desync, and one read on two that share
/// a node escalates on its distance from it (`CarriedSection::site`), so
/// every two arcs' cells, widened so, share no point ([`stand`]), except
/// where one of the two meets the box of a node both arcs end at: there
/// the arcs meet, and a site escalates. Two arcs joined on a closed wall's
/// seam meet at their joint alike, where every site the two cells share
/// lies in its box ([`Joint`]).
///
/// **Refined until that resolves**: the cells of two arcs that meet are
/// halved, the cleared halves dropped, round by round, until no pair is
/// left, so an arc with no close neighbour keeps its first reading.
/// Short of that the loop stops through `geom_core::descent`
/// ([`geom_core::descent::Descent::stop`]), and the arcs still meeting carry
/// neither, the refusal naming the stop:
///
/// - **the stall** ([`PadsStop::Stall`]): the pair has stopped
///   narrowing. What is watched is the share of the halves still
///   meeting, the meeting cells that can be halved over `2^round`, read
///   once a [`CYCLE`]. It falls whenever a half is cleared or parts from
///   the other arc, and holds where every half is kept. Two cycles
///   running that do not lower it stall, as does a round in which no
///   meeting cell can be halved (a node's box is kept whole, and is not
///   counted);
/// - **the work bound** ([`PadsStop::Work`]): the next round would pass
///   [`REFINE_PER_CELL`] halvings a cell of the section's first reading
///   ([`REFINE_FLOOR`] at least).
///
/// An arc whose cell does not read in a round carries that refusal and
/// is held apart from none. The carry takes no section one of whose
/// components refuses (`PairSection::carry` collects every component's
/// result), so no arc is carried on an apartness that arc was left out
/// of.
pub(super) fn apart_but_at<W: Walls>(
    arcs: &mut [Listed<W>],
    joints: &[Joint],
    band: Band,
) -> Vec<Option<CarryRefusal>> {
    let by = band.escalate();
    let count = |a: &Listed<W>| a.cells().map_or(0, |e| e.cells.len());
    let mut active: Vec<Vec<usize>> = arcs.iter().map(|a| (0..count(a)).collect()).collect();
    let first: usize = arcs.iter().map(count).sum();
    let mut work = Counter::new(Allowed::fixed(Cap::new(
        &Counted {
            name: "section_refine_work",
            unit: "cells halved",
        },
        REFINE_FLOOR.max(REFINE_PER_CELL.saturating_mul(first)),
    )));
    let mut descent: Option<Descent<()>> = None;
    for round in 0u32.. {
        let scan = Scan::of(arcs, joints, &active, by);
        if scan.worst.iter().all(Option::is_none) {
            break;
        }
        let cost = scan.halvable(arcs);
        if round % CYCLE == 0 {
            #[allow(clippy::cast_precision_loss)]
            let share = cost as f64 * 0.5f64.powi(i32::try_from(round).unwrap_or(i32::MAX));
            descent = Some(Descent::after(descent.take(), share, ()));
        }
        let wall = (!work.admits(cost)).then_some(PadsStop::Work);
        let stop = descent.as_ref().and_then(|d| d.stop(cost == 0, wall));
        if let Some(stop) = stop {
            let stop = match stop {
                Stop::Stall => PadsStop::Stall,
                Stop::Wall(wall) => wall,
            };
            return scan
                .worst
                .iter()
                .map(|w| w.map(|(gap, pads)| CarryRefusal::PadsMeet { pads, gap, stop }))
                .collect();
        }
        work.spend(cost);
        for (i, arc) in arcs.iter_mut().enumerate() {
            let Listed::Arc(Ok(e)) = arc else { continue };
            match e.halved(&scan.meets[i], &scan.near[i]) {
                Ok((cells, live)) => {
                    e.cells = cells;
                    active[i] = live;
                }
                Err(refusal) => {
                    *arc = Listed::Arc(Err(refusal));
                    active[i].clear();
                }
            }
        }
    }
    vec![None; arcs.len()]
}
