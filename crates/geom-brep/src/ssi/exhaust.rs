//! **In-op exhaustiveness** — the never-silence obligation, mechanized
//! (M5 PR 7 spec §4, C3).
//!
//! Marching finds what it is seeded onto. The banked principle names
//! the classic silent disaster — a small loop nobody seeded and nobody
//! missed *loudly* — so found-ness here is never allowed to depend on
//! luck. The bounded domain is subdivided and **every** cell must
//! finish in one of three states:
//!
//! 1. **excluded** — a certified enclosure of `f₁` (or `f₂`, or the
//!    chart form `φ`) over the cell does not contain zero, so no
//!    solution can be in it (on the chart lane, the boundary pass's
//!    mean-value enclosure over a cell beside the wall's boundary
//!    counts too);
//! 2. **accounted** — the cell lies inside a found branch's uniqueness
//!    tube, where limb 3 already proved there is exactly one arc, or
//!    inside a boundary contact's certified region, where the boundary
//!    pass proved the solution set lies within the region's reach of
//!    a corner or side of the wall (at a corner, at most one arc)
//!    (`super::boundary`); the receipt counts the two apart;
//! 3. **refine** — split and recurse.
//!
//! At the named floor [`SSI_FLOOR`]·ε a cell that is still in state 3
//! ends the operation with the typed
//! `SsiExhaustivenessInconclusive` refusal. "Every branch found" is
//! then a theorem about enclosures, or it is a typed failure. It is
//! never silence.
//!
//! The floor itself is minted once over the domain it bisects
//! ([`SweepFloor`]), and that door refuses a floor no bisection of the
//! domain can reach: one that is not a positive finite width, or one
//! narrower than the finest cell at the domain's largest coordinate. It
//! refuses by name ([`SsiError::FloorUnresolvable`]) with the rate that
//! crossed it, so the cell budget never answers for a floor no cell can
//! reach. An attainable floor can still spend the budget by cell count.
//!
//! Every length on a receipt or on that refusal is in the units its
//! own lane measures cells in, and the receipt says which lane that
//! was: [`ExhaustLane`] carries the chart lane's certified
//! [`SupSpeed`] beside the tag, so metres come from
//! [`Exhaustiveness::floor_meters`] rather than from a caller holding
//! the rate by hand. Which bound direction a crossing needs is the
//! rate pair's own rule, stated once in `geom_core::predicate`'s
//! module doc.
//!
//! # The subdivision is also the seed generator — on the caller's word
//!
//! The same recursion, run at the coarser [`SSI_SEED_FLOOR`]·extent
//! floor, returns the cells that survived exclusion. Their centers are
//! the marcher's seeds. A branch that touches no domain boundary — the
//! interior small loop that boundary seeding provably cannot reach — is
//! found here or the operation refuses; there is no third outcome.
//!
//! One structure, two duties — and **which duty is a parameter the
//! caller states**, never a condition the recursion reads off its own
//! input. [`seed_r3`] and [`seed_chart_partner`] generate seeds: they take
//! no tube set and cannot refuse at the floor. [`account_r3`] and
//! [`account_chart_partner`] discharge the obligation: they return the
//! receipt and nothing else, and they refuse at the floor unconditionally
//! — including when their tube set is empty, which is precisely the run
//! that has proved nothing: every seed failed to refine, or every
//! certified branch yielded no window worth banking. Nothing in either
//! signature can express the other duty's answer.
//!
//! # Brute force, deliberately, for now
//!
//! Cells are enumerated by recursive bisection on the widest axis with
//! a fixed tie-break (D9). PR 8's BVH swaps in under its already-merged
//! differential suite when profiling asks for it; the plan explicitly
//! permits brute force here and nothing in the contract changes when
//! the pruning does.

use geom::Surface;
use geom_core::Bounds;
use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::interval::certification::Certification;
use geom_core::interval::max_bound;
use geom_core::{Interval, Point3, SizedPass, SupSpeed};

use super::SsiError;
use super::enclose::{Box3, UvWindow, has_implicit_enclosure, implicit_sign_enclosure};
use super::four::{Box4, PairBoxes};
use crate::recourse::{RefusedArm, RefusedSide, SizedDecision};

/// The refinement floor, as a multiple of ε: a cell narrower than this
/// is not split again. Fixed and named (C3: "a named constant tied to
/// ε").
pub const SSI_FLOOR: f64 = 1.0;

/// The seed-generation floor, as a fraction of the caller's named
/// **extent** (not of ε — see `SsiDomain::seed_floor`): a seed only has
/// to land in Newton's basin, whose size is a property of the geometry.
pub const SSI_SEED_FLOOR: f64 = 1.0 / 64.0;

/// The cell budget. Exceeding it is a typed refusal, never a silent
/// truncation of the search.
// work-bound: cap — the section refuses as `SsiError::CellBudget`
pub const SSI_MAX_CELLS: usize = 200_000;

/// The cells that the regularity sweep of a spline wall against an implicit
/// surface reads of one piece ([`sweep_chart_regular`]), and the pieces it
/// reads of one crease line.
///
/// A sweep that spends it hands the pair to the whole reading, which counts
/// and marches every component where the sweep would have shown that each
/// reaches a side. So it is a number of its own, and [`SSI_MAX_CELLS`],
/// which refuses, can move without it.
// work-bound: construction — the whole reading marches every component in the sweep's place
pub(crate) const REGULARITY_CELLS: usize = 200_000;

/// **Which lane a receipt came from**, and the rate that lane's
/// lengths were stated in.
///
/// The subdivision decides `cell.width() <= floor` in whatever units
/// its own cells are measured in — metres for the ℝ³ lane's boxes,
/// chart parameter units for the chart lane's rectangles — so a length
/// on a receipt means nothing without the lane that produced it. The
/// chart arm carries the certified chart speed that crossed the
/// caller's metre floor into those units, which is what
/// [`Exhaustiveness::floor_meters`] crosses back, and which is the
/// number a caller reading a refusal needs in order to tell a fine
/// floor from a slow chart.
///
/// The rate is a [`SupSpeed`] by signature. An
/// [`InfSpeed`](geom_core::InfSpeed) cannot reach this arm:
///
/// ```compile_fail,E0308
/// use geom_brep::ExhaustLane;
/// use geom_core::InfSpeed;
/// let _ = ExhaustLane::Chart { speed: InfSpeed::new(2.0_f64) };
/// ```
///
/// Its twin differs in one respect — the tag matches the arm — and
/// compiles:
///
/// ```
/// use geom_brep::ExhaustLane;
/// use geom_core::SupSpeed;
/// let _ = ExhaustLane::Chart { speed: SupSpeed::new(2.0_f64) };
/// ```
///
/// Stable rustdoc checks only that a `compile_fail` block fails to
/// build and not which error it is, which is what the twin is for: a
/// typo shared by both would redden it. The code was read off `rustc`
/// at `rustc` 1.97.0.
///
/// No `PartialEq`: [`SupSpeed`] has none, by the `Real` surface's rule
/// that a tagged rate is never compared without `get()`.
///
/// **Why a tag rather than public rate fields.** The in-tree receipt
/// with the same duty, `offset_meters::PatchRegularity`, carries its
/// rates as public `SupSpeed` fields, which it can because every
/// patch it describes has them. A receipt here comes from one of two
/// subdivisions and only one of them has a rate at all, so a public
/// field would have to be an `Option` — or a fabricated number — on
/// the ℝ³ lane, and the unit a length is stated in would still be
/// read off something other than the rate. The tag answers both at
/// once: which lane, and the rate if that lane has one.
#[derive(Clone, Copy, Debug)]
pub enum ExhaustLane {
    /// Cells are boxes in ℝ³ and every length on the receipt is
    /// already metres. No rate exists on this lane: nothing on the
    /// path divides or multiplies by one.
    R3,
    /// Cells are rectangles in a surface's parameter domain, so every
    /// length on the receipt is in chart units.
    Chart {
        /// Metres per chart parameter unit — the certified bound the
        /// caller's metre floor was divided by, and the one the
        /// receipt's lengths are multiplied back through.
        speed: SupSpeed<f64>,
    },
}

impl ExhaustLane {
    /// **The one crossing**: a length this lane stated, read in metres.
    ///
    /// Every metre reading either type offers goes through here, so
    /// which lane needs a multiply is decided once. On ℝ³ the value
    /// already is metres; on the chart lane [`SupSpeed::to_meters`] is
    /// one operation, so the reading is the bare product's bits.
    #[must_use]
    pub fn meters(self, x: f64) -> f64 {
        match self {
            Self::R3 => x,
            Self::Chart { speed } => speed.to_meters(x),
        }
    }

    /// The certified rate this lane's lengths are stated in, or `None`
    /// on the lane that has no rate. The `Option` is the ℝ³ lane's
    /// answer, not an unknown: nothing on that path divides or
    /// multiplies by a speed.
    #[must_use]
    pub fn speed(self) -> Option<SupSpeed<f64>> {
        match self {
            Self::R3 => None,
            Self::Chart { speed } => Some(speed),
        }
    }
}

/// How a chart-lane text names the rate it crossed with.
#[derive(Clone, Copy)]
pub(super) enum RateClause {
    /// Name the certified speed inside the metre reading's own
    /// parenthesis. Each text does this exactly once.
    Name,
    /// State the metres and stop — the text names the rate elsewhere.
    Omit,
    /// Start from the metres the length was divided from, and name the
    /// rate that divided them. A floor the chart cannot carry is read
    /// this way, because crossing it back through the rate would print
    /// a different number from the one the caller named.
    From {
        /// The length in metres the chart length was crossed from.
        meters: f64,
    },
}

/// **One spelling of a chart-lane length**, for every chart-lane
/// `Display`.
///
/// A chart-unit number is unreadable without the metres it stands for
/// and the rate that crossed it, and the receipt and the refusals make
/// the same claim about the same pair, so they write it with the same
/// words.
pub(super) fn write_chart_length(
    f: &mut core::fmt::Formatter<'_>,
    x: f64,
    speed: SupSpeed<f64>,
    rate: RateClause,
) -> core::fmt::Result {
    let m = speed.to_meters(x);
    match rate {
        RateClause::Name => write!(
            f,
            "{x:e} chart units ({m:e} m at a certified chart speed of {:e} m per \
             chart unit)",
            speed.get()
        ),
        RateClause::Omit => write!(f, "{x:e} chart units ({m:e} m)"),
        RateClause::From { meters } => write!(
            f,
            "{meters:e} m is {x:e} chart units at a certified chart speed of {:e} m per \
             chart unit",
            speed.get()
        ),
    }
}

/// What the subdivision proved about the domain.
#[derive(Clone, Copy, Debug)]
pub struct Exhaustiveness {
    /// Which lane proved it, and — on the chart lane — the rate this
    /// receipt's lengths are stated in.
    pub lane: ExhaustLane,
    /// Cells examined in total.
    pub examined: u32,
    /// Cells proved solution-free by enclosure.
    pub excluded: u32,
    /// Cells proved to lie inside a found branch's uniqueness tube.
    pub accounted: u32,
    /// Cells proved to lie inside a boundary contact's certified region
    /// ([`super::SsiBoundaryContact`]): within the region's reach of a
    /// corner or side of the wall.
    pub contact: u32,
    /// Cells that were neither, and were split — the interior nodes of
    /// the subdivision tree. Reported so the receipt adds up:
    /// `examined == excluded + accounted + contact + refined`, with
    /// every LEAF in one of the first three. That identity is the
    /// theorem.
    ///
    /// It holds for every receipt that escapes this module, because only
    /// the accounting duty returns one: there, a leaf is excluded,
    /// accounted, or the typed refusal, so no leaf can land outside a
    /// bucket. The seeding duty's surviving leaves are the seeds, and
    /// [`seed_r3`] / [`seed_chart_partner`] hand back no receipt at all.
    pub refined: u32,
    /// The deepest recursion reached.
    pub max_depth: u32,
    /// The floor used, in [`lane`](Self::lane)'s own units: the units
    /// `cell.width() <= floor` was decided in. [`Self::floor_meters`]
    /// reads it in metres.
    pub floor: f64,
}

impl Exhaustiveness {
    /// The refinement floor in metres, whichever lane this is.
    ///
    /// On the chart lane this is the caller's own metre floor come
    /// back: it was divided into chart units by this rate and is
    /// multiplied back through it, so what a reader sees is that round
    /// trip's two roundings, not a new measurement.
    #[must_use]
    pub fn floor_meters(&self) -> f64 {
        self.lane.meters(self.floor)
    }
}

impl core::fmt::Display for Exhaustiveness {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "ssi exhaustiveness: {} cells to depth {} — {} excluded, {} accounted by a \
             branch, {} by a boundary contact region, {} refined — ",
            self.examined,
            self.max_depth,
            self.excluded,
            self.accounted,
            self.contact,
            self.refined
        )?;
        match self.lane {
            ExhaustLane::R3 => write!(
                f,
                "on the ℝ³ lane, at the refinement floor {:e} m",
                self.floor
            ),
            ExhaustLane::Chart { speed } => {
                write!(f, "on the chart lane, at the refinement floor ")?;
                write_chart_length(f, self.floor, speed, RateClause::Name)
            }
        }
    }
}

/// **What the subdivision could not prove** — the payload of
/// [`SsiError::ExhaustivenessInconclusive`].
///
/// A named payload rather than four fields on the variant, mirroring
/// [`Exhaustiveness`]: the two metre readings belong to this refusal
/// and to no other refusal in the taxonomy, so hung on the error they
/// had to answer for twenty variants and hand back an `Option` that
/// every caller who had already matched the variant knew was `Some`.
#[derive(Clone, Copy, Debug)]
pub struct ExhaustivenessRefusal {
    /// Which lane's subdivision refused, and — on the chart lane — the
    /// rate this refusal's two lengths are stated in.
    pub lane: ExhaustLane,
    /// The offending cell's width, in [`lane`](Self::lane)'s own units.
    /// [`Self::cell_width_meters`] reads it in metres.
    pub cell_width: f64,
    /// The floor it hit, in the same units. [`Self::floor_meters`]
    /// reads it in metres.
    pub floor: f64,
    /// Cells examined before the refusal.
    pub examined: u32,
}

impl ExhaustivenessRefusal {
    /// The offending cell's width in metres.
    ///
    /// On the chart lane this is the cell's widest side times the
    /// larger axis's certified chart speed: a bound on how far the
    /// surface moves along ONE parameter direction across the cell. It
    /// is not a bound on the unproved region's size. The two directions
    /// add, so the cell's image in metres can be up to twice this
    /// across, and the speed is an upper bound, so it can also be much
    /// less.
    #[must_use]
    pub fn cell_width_meters(&self) -> f64 {
        self.lane.meters(self.cell_width)
    }

    /// The refinement floor in metres.
    ///
    /// On the chart lane this is the caller's own metre floor come
    /// back: it was divided into chart units by this rate and is
    /// multiplied back through it, so what a reader sees is that round
    /// trip's two roundings, not a second measurement.
    #[must_use]
    pub fn floor_meters(&self) -> f64 {
        self.lane.meters(self.floor)
    }
}

/// Which of the subdivision's two floors a [`FloorRefusal`] is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FloorKind {
    /// The seeding floor, a fraction of the caller's extent
    /// ([`SSI_SEED_FLOOR`]).
    Seeding,
    /// The accounting floor, a multiple of ε ([`SSI_FLOOR`]): the proof
    /// obligation's.
    Accounting,
    /// The accounting floor in metres, minted again over one boundary
    /// curve's parameter domain at that curve's own speed: the width the
    /// boundary section isolates its roots to
    /// ([`crate::boundary_section`]).
    Section,
}

impl FloorKind {
    fn name(self) -> &'static str {
        match self {
            Self::Seeding => "seeding floor",
            Self::Accounting => "accounting floor",
            Self::Section => "boundary section floor",
        }
    }
}

/// What is wrong with a floor ([`FloorRefusal::fault`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FloorFault {
    /// The floor in metres is not a positive finite length. The caller's
    /// domain knobs (`extent`, `floor_scale`) are what it is made of.
    NotALength,
    /// The floor in metres is a length, but divided by the chart speed
    /// it is not finite: the surface moves so slowly across its
    /// parameters that the floor spans no finite parameter width.
    Overflows,
    /// The domain's largest coordinate is not a finite number, so it
    /// has no resolution to compare the floor with. Every SSI door
    /// checks the caller's domain first, and the chart lane's root is a
    /// validated knot domain, so nothing a caller holds reaches it.
    DomainUnreadable,
    /// The floor is narrower than the finest cell bisection can cut
    /// where the domain reaches furthest from zero, so the subdivision
    /// can never refine to it there.
    BelowResolution {
        /// The finest cell's width there, in the lane's units: the
        /// width the lane's own cell measure gives two adjacent floats
        /// just below `reach`.
        resolution: f64,
        /// The domain's largest coordinate magnitude, in the lane's
        /// units.
        reach: f64,
    },
}

/// **A floor the subdivision's domain cannot resolve** — the payload of
/// [`SsiError::FloorUnresolvable`].
///
/// The subdivision stops refining a cell once its width is at most the
/// floor. A floor no cell can reach would leave the cell budget to
/// answer in its place. That is the wrong diagnosis: the floor was
/// never usable, and the refusal says why by the rate that crossed it.
#[derive(Clone, Copy, Debug)]
pub struct FloorRefusal {
    /// Which lane's domain, and on the chart lane the rate the metres
    /// were divided by.
    pub lane: ExhaustLane,
    /// Which floor.
    pub floor: FloorKind,
    /// The floor in metres, as the caller's domain named it.
    pub meters: f64,
    /// The floor in [`lane`](Self::lane)'s own units: `meters` itself on
    /// ℝ³, `meters` divided by the chart speed on the chart lane.
    pub width: f64,
    /// What is wrong with it.
    pub fault: FloorFault,
}

impl FloorRefusal {
    /// The ending at `reading` (D4 ¶1). A floor too fine for its domain
    /// is the geometry's scale, decided exactly (no band, so no
    /// tolerance is named); a floor that is not a length is the
    /// caller's knobs; an unreadable root is no input's.
    #[must_use]
    pub fn ending(&self, reading: impl Into<crate::recourse::ReadAt>) -> String {
        let reading = reading.into();
        self.end(reading).render(reading)
    }

    /// [`Self::ending`]'s [`crate::recourse::End`], which a door's
    /// standing reads too. A floor that is not a length is the caller's
    /// knobs: invalid input, row 1(a).
    #[must_use]
    pub fn end(&self, _reading: crate::recourse::ReadAt) -> crate::recourse::End<'static> {
        use crate::recourse::End;
        let decision = match (self.fault, self.lane) {
            (FloorFault::NotALength, _) => {
                return End::Text(
                    "Recourse: give the domain a feature extent and floor scale whose \
                     floors are positive finite lengths"
                        .into(),
                    Err(geom_core::ladder::Aborts),
                );
            }
            (FloorFault::DomainUnreadable, _) => return End::Defect,
            (FloorFault::Overflows, _) => CHART_TOO_SLOW,
            (FloorFault::BelowResolution { .. }, ExhaustLane::R3) => R3_SCALE,
            (FloorFault::BelowResolution { .. }, ExhaustLane::Chart { .. }) => CHART_SCALE,
        };
        End::Sized(decision, RefusedArm::SignCertain(None))
    }
}

/// The ℝ³ lane's floor is finer than the slab's coordinates resolve:
/// the geometry sits too far from the origin for ε.
pub(super) const R3_SCALE: SizedDecision = SizedDecision {
    lever: "move the geometry nearer the origin, within the model's size range, where its \
            coordinates resolve the tolerance",
    size: "scale",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The chart lane's floor is finer than the wall's parameters resolve:
/// the wall moves more than the floor across the smallest step of its
/// parameters.
pub(super) const CHART_SCALE: SizedDecision = SizedDecision {
    lever: "bring the spline face within the model's size range, or its parameter domain nearer \
            zero, so its finest parameter step moves it less than the tolerance",
    size: "scale",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The chart lane's floor spans no finite parameter width: the wall is
/// too small for the floor to be stated in its parameters.
const CHART_TOO_SLOW: SizedDecision = SizedDecision {
    lever: "bring the spline face within the model's size range; it is too small for a length \
            in metres to be stated in its parameters",
    size: "scale",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

impl core::fmt::Display for FloorRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (meters, width) = (self.meters, self.width);
        write!(f, "the {} ", self.floor.name())?;
        match (self.lane, self.fault) {
            // A metre floor that is no length has no chart width to state.
            (ExhaustLane::R3, _) | (_, FloorFault::NotALength) => write!(f, "{meters:e} m")?,
            (ExhaustLane::Chart { speed }, _) => {
                write_chart_length(f, width, speed, RateClause::From { meters })?;
            }
        }
        let unit = match self.lane {
            ExhaustLane::R3 => "m",
            ExhaustLane::Chart { .. } => "chart units",
        };
        match self.fault {
            FloorFault::NotALength => write!(
                f,
                ", made of the domain's extent and floor scale, is not a positive finite \
                 length, so the subdivision has no width to refine to"
            ),
            FloorFault::Overflows => write!(
                f,
                ", which is not a finite width: the surface moves too slowly across its \
                 parameters for the floor to be stated in them"
            ),
            FloorFault::DomainUnreadable => write!(
                f,
                ", over a domain whose largest coordinate is not a finite number, which has \
                 no resolution to compare it with"
            ),
            FloorFault::BelowResolution { resolution, reach } => write!(
                f,
                ", which the domain cannot resolve: where it reaches {reach:e} {unit} from \
                 zero its finest cell is {resolution:e} {unit} wide"
            ),
        }
    }
}

/// **The subdivision's floor, minted once over the domain it bisects.**
///
/// Holding one is the proof that the floor is a positive finite width
/// in the lane's units and that bisection of `root` can reach it: no
/// cell of the domain is too wide to split yet too narrow for the split
/// to land strictly inside it. Every sweep takes its root from here, so
/// a floor checked against one domain cannot be used against another.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SweepFloor<C> {
    root: C,
    lane: ExhaustLane,
    width: f64,
}

impl SweepFloor<Box3> {
    /// The ℝ³ lane's floor over `root`: a length in metres, which is
    /// already the lane's unit.
    ///
    /// # Errors
    ///
    /// [`SsiError::FloorUnresolvable`] as [`SweepFloor::mint`].
    pub(crate) fn r3(root: Box3, meters: f64, floor: FloorKind) -> Result<Self, SsiError> {
        Self::mint(root, ExhaustLane::R3, floor, meters, meters)
    }
}

impl SweepFloor<UvRect> {
    /// The chart lane's floor over `root`: `meters` divided into chart
    /// units by `speed`, the certified chart speed the lane's receipts
    /// cross back through.
    ///
    /// # Errors
    ///
    /// [`SsiError::FloorUnresolvable`] as [`SweepFloor::mint`].
    pub(crate) fn chart(
        root: UvRect,
        meters: f64,
        speed: SupSpeed<f64>,
        floor: FloorKind,
    ) -> Result<Self, SsiError> {
        let lane = ExhaustLane::Chart { speed };
        Self::mint(root, lane, floor, meters, speed.to_param(meters))
    }
}

impl SweepFloor<ParamSpan> {
    /// A boundary curve's section floor over its parameter domain
    /// `root`: `meters` divided into the curve's parameter units by
    /// `speed`, a certified sup of the curve's speed.
    ///
    /// # Errors
    ///
    /// [`SsiError::FloorUnresolvable`] as [`SweepFloor::mint`].
    pub(crate) fn section(
        root: ParamSpan,
        meters: f64,
        speed: SupSpeed<f64>,
    ) -> Result<Self, SsiError> {
        let lane = ExhaustLane::Chart { speed };
        Self::mint(
            root,
            lane,
            FloorKind::Section,
            meters,
            speed.to_param(meters),
        )
    }
}

impl SweepFloor<UvRect> {
    /// This floor over `root`, a rectangle inside the one it was minted
    /// over: the same width and lane, its resolution held, since a
    /// sub-rectangle reaches no further than its parent. `None` for a
    /// rectangle outside the floor's root.
    pub(crate) fn within(self, root: UvRect) -> Option<Self> {
        let inside = |a: (f64, f64), b: (f64, f64)| b.0 <= a.0 && a.0 <= a.1 && a.1 <= b.1;
        (inside(root.u, self.root.u) && inside(root.v, self.root.v))
            .then_some(Self { root, ..self })
    }

    /// The rectangle the floor was minted over.
    pub(crate) fn root(self) -> UvRect {
        self.root
    }
}

impl<C: SweepCell> SweepFloor<C> {
    /// The one door.
    ///
    /// # Errors
    ///
    /// [`SsiError::FloorUnresolvable`] when `meters` is not a positive
    /// finite length, when `width` is not finite, or when `width` is
    /// below the width of the finest cell bisection can cut at the
    /// root's largest coordinate — the exact boundary, below which the
    /// split of that cell returns the cell itself.
    fn mint(
        root: C,
        lane: ExhaustLane,
        floor: FloorKind,
        meters: f64,
        width: f64,
    ) -> Result<Self, SsiError> {
        let refuse = |fault| {
            Err(SsiError::FloorUnresolvable(FloorRefusal {
                lane,
                floor,
                meters,
                width,
                fault,
            }))
        };
        if !(meters.is_finite() && meters > 0.0) {
            return refuse(FloorFault::NotALength);
        }
        if !width.is_finite() {
            return refuse(FloorFault::Overflows);
        }
        let reach = root.reach();
        if !reach.is_finite() {
            return refuse(FloorFault::DomainUnreadable);
        }
        let resolution = C::finest_at(reach).width();
        if width < resolution {
            return refuse(FloorFault::BelowResolution { resolution, reach });
        }
        Ok(Self { root, lane, width })
    }

    /// The floor, in the lane's units.
    pub(crate) fn width(self) -> f64 {
        self.width
    }
}

/// **Which of the subdivision's two duties the caller is asking for.**
///
/// The recursion is one structure with two jobs, and the job is named
/// by the caller. It is deliberately not inferable from the data: an
/// empty tube set is a legitimate accounting input — the run where
/// nothing was found, and therefore nothing is proved — not a request
/// to generate seeds.
///
/// Private to this module, and every constructor of it is inside one of
/// the four entry points below, so no caller can name the wrong duty.
#[derive(Clone, Copy)]
enum SweepDuty<'a, C> {
    /// Return the centers of the cells that survived exclusion.
    Seed,
    /// Prove every leaf is excluded or lies inside one of these
    /// uniqueness tubes or contact regions; refuse at the floor
    /// otherwise.
    Account {
        /// The uniqueness tubes limb 3 banked, in the floor's lane's
        /// units.
        tubes: &'a [C],
        /// The certified regions of the boundary contacts, in the same
        /// units.
        regions: &'a [C],
        /// Cells the boundary pass proved the plane misses, by the same
        /// mean-value enclosure the exclusion reads: a distance of one
        /// sign at the boundary and a slope carrying it further from
        /// zero inward.
        clear: &'a [C],
    },
    /// Stop at every cell `regular` holds, and stop the sweep at the
    /// first cell that is neither excluded nor regular at the floor,
    /// handed to `unread`: the spline × implicit pose's regularity sweep,
    /// which declines there.
    Regular {
        /// Whether a cell is accounted without reaching the floor.
        regular: &'a dyn Fn(C) -> bool,
        /// Takes the floor cell the sweep stops at.
        unread: &'a dyn Fn(C),
    },
}

/// Which certificate accounts for a cell ([`SweepDuty::accounts`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Accounted {
    /// The boundary pass's enclosure: no solution in it.
    Clear,
    /// A found branch's uniqueness tube.
    Tube,
    /// A boundary contact's certified region.
    Contact,
    /// The regularity sweep's: `∇φ` bounded off zero over it, or the
    /// cell inside a decided critical point's region, which holds `∇φ`'s
    /// one zero.
    Regular,
}

impl<C: SweepCell> SweepDuty<'_, C> {
    /// The cells the duty may read: the regularity sweep's are part of the
    /// construction ([`REGULARITY_CELLS`]), and any other duty's a cap that
    /// refuses ([`SSI_MAX_CELLS`]).
    fn budget(self) -> usize {
        match self {
            Self::Regular { .. } => REGULARITY_CELLS,
            Self::Seed | Self::Account { .. } => SSI_MAX_CELLS,
        }
    }

    /// Whether limb 3 or the boundary pass has already proved what is in
    /// this cell, and which. Seeding proves nothing about any cell, so
    /// the answer is `None` because of the duty — not because a tube
    /// set happens to be empty.
    fn accounts(self, cell: C) -> Option<Accounted> {
        match self {
            Self::Seed => None,
            Self::Regular { regular, .. } => regular(cell).then_some(Accounted::Regular),
            Self::Account {
                tubes,
                regions,
                clear,
            } => {
                if clear.iter().any(|c| cell.contained_in(*c)) {
                    Some(Accounted::Clear)
                } else if tubes.iter().any(|t| cell.contained_in(*t)) {
                    Some(Accounted::Tube)
                } else if cell.covered_by(regions) {
                    Some(Accounted::Contact)
                } else {
                    None
                }
            }
        }
    }
}

/// A cell of the subdivision. The two lanes differ in their shape and
/// in what a survivor hands the marcher; everything the recursion does
/// with a cell is here, so the recursion itself is written once.
pub(crate) trait SweepCell: Copy {
    /// What a surviving cell gives the marcher to start from.
    type Seed;

    /// The widest side, in the lane's own units — what the floor is
    /// compared against.
    fn width(self) -> f64;
    /// The seed a survivor contributes: the cell's center.
    fn seed(self) -> Self::Seed;
    /// Bisect the widest axis with a fixed tie-break (D9).
    fn split(self) -> (Self, Self);
    /// Containment, for the accounting test against a tube.
    fn contained_in(self, other: Self) -> bool;
    /// Containment in the contact regions: inside one of them, unless
    /// the lane's regions hold a cell together.
    fn covered_by(self, regions: &[Self]) -> bool {
        regions.iter().any(|r| self.contained_in(*r))
    }
    /// The largest coordinate magnitude over the cell's sides (`NaN`
    /// when a side has none).
    fn reach(self) -> f64;
    /// The finest cell bisection can cut at coordinate magnitude
    /// `reach`: two adjacent floats just below it on every side, which
    /// no split separates. The door reads its width through
    /// [`SweepCell::width`], so the floor and the sweep measure it alike.
    fn finest_at(reach: f64) -> Self;
}

impl SweepCell for Box3 {
    type Seed = Point3<f64>;

    fn width(self) -> f64 {
        Box3::width(self)
    }
    fn seed(self) -> Point3<f64> {
        self.center()
    }
    fn split(self) -> (Self, Self) {
        Box3::split(self)
    }
    fn contained_in(self, other: Self) -> bool {
        Box3::contained_in(self, other)
    }
    fn reach(self) -> f64 {
        [self.y.mag(), self.z.mag()]
            .into_iter()
            .fold(self.x.mag(), max_bound)
    }
    fn finest_at(reach: f64) -> Self {
        let side = Interval::from_bounds(reach.next_down(), reach);
        Self {
            x: side,
            y: side,
            z: side,
        }
    }
}

/// The recursion's own bookkeeping: counts, in no units and on no
/// lane.
///
/// The lane belongs to the ANSWER rather than to the walk. Both
/// seeding doors could name their lane — [`seed_r3`] is on ℝ³ and
/// [`seed_chart_partner`] holds the chart rate — and neither has
/// anywhere to put it: a seeding run's survivors are seeds and it
/// returns no receipt at all. So the two accounting doors attach the
/// lane to this, where it is read, rather than the walk carrying a
/// tag half its callers discard.
#[derive(Clone, Copy, Debug, Default)]
struct SweepTally {
    examined: u32,
    excluded: u32,
    accounted: u32,
    contact: u32,
    refined: u32,
    max_depth: u32,
}

impl SweepTally {
    /// The receipt this walk earned, stated on `lane` and in `lane`'s
    /// own units.
    fn receipt(self, lane: ExhaustLane, floor: f64) -> Exhaustiveness {
        Exhaustiveness {
            lane,
            examined: self.examined,
            excluded: self.excluded,
            accounted: self.accounted,
            contact: self.contact,
            refined: self.refined,
            max_depth: self.max_depth,
            floor,
        }
    }
}

/// **The one recursion**, shared by both lanes and its three duties.
///
/// The kernel's bisection walk ([`geom_core::bisect::bisect_within`]):
/// iterative, so recursion depth is not a stack-overflow path, and
/// depth-first, earlier half first — same cells, same order, every run
/// (D9) — within the duty's cell budget ([`SweepDuty::budget`]). `excluded` answers
/// the lane's own question: does a certified enclosure over this cell
/// exclude its locus, or is the enclosure unusable (a typed refusal)?
///
/// The duties differ by `duty`, never by the shape of the data, in two
/// places: at (ii), what accounts for a cell (nothing when seeding, a
/// tube, region or clear cell when accounting, a regular cell for the
/// regularity sweep), and at the floor, where seeding banks the
/// survivor, accounting refuses, and the regularity sweep hands it on and
/// stops.
/// Every other line — the budget,
/// the bookkeeping, the exclude/account/refine ladder — is written once,
/// so the never-silence refusal cannot be edited in one lane and
/// forgotten in the other.
fn sweep<C: SweepCell>(
    floor: SweepFloor<C>,
    duty: SweepDuty<'_, C>,
    excluded: impl Fn(C) -> Result<bool, SsiError>,
) -> Result<(SweepTally, Vec<C::Seed>), SsiError> {
    let (lane, width, budget) = (floor.lane, floor.width(), duty.budget());
    let mut stats = SweepTally::default();
    let mut out = Vec::new();
    let walked = bisect_within(
        [(floor.root, 0u32)],
        &mut Budget::new(budget),
        |(cell, depth)| -> Step<(C, u32), Result<(), SsiError>> {
            stats.examined += 1;
            stats.max_depth = stats.max_depth.max(depth);

            // (i) exclusion: no solution can be in this cell.
            match excluded(cell) {
                Ok(true) => {
                    stats.excluded += 1;
                    return Step::Settled;
                }
                Ok(false) => {}
                Err(e) => return Step::Stop(Err(e)),
            }
            // (ii) accounted: inside a found branch's uniqueness tube, or
            // a boundary contact's certified region.
            match duty.accounts(cell) {
                Some(Accounted::Clear) => {
                    stats.excluded += 1;
                    return Step::Settled;
                }
                Some(Accounted::Tube) => {
                    stats.accounted += 1;
                    return Step::Settled;
                }
                Some(Accounted::Contact) => {
                    stats.contact += 1;
                    return Step::Settled;
                }
                Some(Accounted::Regular) => return Step::Settled,
                None => {}
            }
            // (iii) refine, unless we are at the floor.
            if cell.width() <= width {
                return match duty {
                    SweepDuty::Seed => {
                        out.push(cell.seed());
                        Step::Settled
                    }
                    SweepDuty::Regular { unread, .. } => {
                        unread(cell);
                        Step::Stop(Ok(()))
                    }
                    SweepDuty::Account { .. } => Step::Stop(Err(
                        SsiError::ExhaustivenessInconclusive(ExhaustivenessRefusal {
                            lane,
                            cell_width: cell.width(),
                            floor: width,
                            examined: stats.examined,
                        }),
                    )),
                };
            }
            stats.refined += 1;
            let (a, b) = cell.split();
            Step::Halve([(a, depth + 1), (b, depth + 1)])
        },
    );
    match walked {
        Err(Exhausted) => Err(SsiError::CellBudget { budget }),
        Ok(Some(Err(e))) => Err(e),
        Ok(Some(Ok(())) | None) => Ok((stats, out)),
    }
}

/// **Seed generation**, ℝ³ lane: the centers of the cells that survived
/// exclusion over the floor's root at the floor.
///
/// # Errors
///
/// As [`account_r3`], minus the floor refusal — seeding has no
/// obligation to discharge, so a cell that reaches the floor is a seed.
pub(crate) fn seed_r3(
    s1: &Surface<f64>,
    s2: &Surface<f64>,
    floor: SweepFloor<Box3>,
) -> Result<Vec<Point3<f64>>, SsiError> {
    let _door = geom_core::steplog::d("seed_r3", "");
    let (_, seeds) = sweep_r3(s1, s2, floor, SweepDuty::Seed)?;
    Ok(seeds)
}

/// **The accounting proof**, ℝ³ lane: every leaf of the subdivision of
/// `root` is excluded by enclosure or lies inside one of `tubes`.
///
/// A cell that is neither, at the floor, is the typed refusal —
/// whatever `tubes` holds, empty included.
///
/// # Errors
///
/// [`SsiError::ExhaustivenessInconclusive`] at the floor,
/// [`SsiError::CellBudget`] if the enumeration exceeds
/// [`SSI_MAX_CELLS`], [`SsiError::UnsupportedCertificate`] when an
/// operand admits no ring-computable enclosure — which, behind this
/// door, means a degenerate instance of a supported kind.
pub(crate) fn account_r3(
    s1: &Surface<f64>,
    s2: &Surface<f64>,
    tubes: &[Box3],
    floor: SweepFloor<Box3>,
) -> Result<Exhaustiveness, SsiError> {
    let _door = geom_core::steplog::d("account_r3", "");
    let duty = SweepDuty::Account {
        tubes,
        regions: &[],
        clear: &[],
    };
    let (tally, _) = sweep_r3(s1, s2, floor, duty)?;
    Ok(tally.receipt(floor.lane, floor.width()))
}

/// The ℝ³ lane's exclusion rule, over the one shared [`sweep`]: a cell
/// is solution-free when a certified enclosure of a function with
/// either surface's implicit sign over it ([`implicit_sign_enclosure`])
/// does not contain zero.
fn sweep_r3(
    s1: &Surface<f64>,
    s2: &Surface<f64>,
    floor: SweepFloor<Box3>,
    duty: SweepDuty<'_, Box3>,
) -> Result<(SweepTally, Vec<Point3<f64>>), SsiError> {
    if !(has_implicit_enclosure(s1.kind()) && has_implicit_enclosure(s2.kind())) {
        return Err(SsiError::WrongLane {
            expected: "two surfaces of kinds the ℝ³ enclosures have arms for",
        });
    }
    sweep(floor, duty, |cell| {
        let e1 = implicit_sign_enclosure(s1, cell);
        let e2 = implicit_sign_enclosure(s2, cell);
        if !e1.is_certified() || !e2.is_certified() {
            // Both kinds are in the roster (above), and none of them
            // divides by a quantity its data can zero: a cylinder's or a
            // sphere's radius is a witness ([`geom::Radius`]), a torus's
            // radii a ring ([`geom::RingTorus`]), so `r > 0` and
            // `|q|² + R² − r² > 0`; a cone's sign enclosure off its gate
            // is its quadric. A refused enclosure is so a form that
            // is no finite number over the cell: a placement or a size that
            // is none (NaN, ∞), or whose square overflows the floats.
            return Err(SsiError::UnsupportedCertificate {
                what: "an operand whose implicit form is no finite number over a cell \
                       (its placement or size not finite, or too large to square) has no \
                       ring-computable implicit enclosure, so its domain cannot be \
                       proved exhausted",
            });
        }
        Ok(excludes_zero(e1) || excludes_zero(e2))
    })
}

/// Whether an enclosure is certified and clear of zero: the exclusion a
/// sweep reads of its partner over a cell.
pub(crate) fn excludes_zero(i: Interval) -> bool {
    i.ends().is_some_and(|i| i.mig() > 0.0)
}

/// A rectangle in a surface's parameter domain — the chart lane's cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UvRect {
    /// `u` bounds, in chart units.
    pub u: (f64, f64),
    /// `v` bounds, in chart units.
    pub v: (f64, f64),
}

impl UvRect {
    /// The rectangle as a [`UvWindow`], or `None` when a side has a NaN
    /// end or is inverted: such a rectangle names no region, and no
    /// reading is taken over it.
    pub(crate) fn window(self) -> Option<UvWindow> {
        UvWindow::new(self.u.0, self.u.1, self.v.0, self.v.1)
    }

    /// Whether the chart point `(u, v)` lies in the rectangle, sides
    /// included.
    pub(crate) fn holds(self, (u, v): (f64, f64)) -> bool {
        u >= self.u.0 && u <= self.u.1 && v >= self.v.0 && v <= self.v.1
    }

    /// The least rectangle holding both.
    pub(crate) fn join(self, o: Self) -> Self {
        Self {
            u: (self.u.0.min(o.u.0), self.u.1.max(o.u.1)),
            v: (self.v.0.min(o.v.0), self.v.1.max(o.v.1)),
        }
    }

    /// The rectangle widened by `pu` along `u` and `pv` along `v` on
    /// each side.
    pub(crate) fn widened(self, (pu, pv): (f64, f64)) -> Self {
        Self {
            u: (self.u.0 - pu, self.u.1 + pu),
            v: (self.v.0 - pv, self.v.1 + pv),
        }
    }

    /// Whether the two rectangles meet, sides included.
    pub(crate) fn meets(self, o: Self) -> bool {
        self.u.0 <= o.u.1 && o.u.0 <= self.u.1 && self.v.0 <= o.v.1 && o.v.0 <= self.v.1
    }

    /// The wider side; `NaN` when either side is, so a NaN side fails
    /// the floor test rather than dropping out of it.
    fn width(self) -> f64 {
        max_bound(self.u.1 - self.u.0, self.v.1 - self.v.0)
    }

    fn center(self) -> (f64, f64) {
        (
            geom::mid_param(self.u.0, self.u.1),
            geom::mid_param(self.v.0, self.v.1),
        )
    }

    fn split(self) -> (Self, Self) {
        if (self.u.1 - self.u.0) >= (self.v.1 - self.v.0) {
            let m = geom::mid_param(self.u.0, self.u.1);
            (
                Self {
                    u: (self.u.0, m),
                    ..self
                },
                Self {
                    u: (m, self.u.1),
                    ..self
                },
            )
        } else {
            let m = geom::mid_param(self.v.0, self.v.1);
            (
                Self {
                    v: (self.v.0, m),
                    ..self
                },
                Self {
                    v: (m, self.v.1),
                    ..self
                },
            )
        }
    }

    /// Whether the rectangle lies in `o`, sides included.
    pub(crate) fn contained_in(self, o: Self) -> bool {
        o.u.0 <= self.u.0 && self.u.1 <= o.u.1 && o.v.0 <= self.v.0 && self.v.1 <= o.v.1
    }
}

impl SweepCell for UvRect {
    type Seed = (f64, f64);

    fn width(self) -> f64 {
        UvRect::width(self)
    }
    fn seed(self) -> (f64, f64) {
        self.center()
    }
    fn split(self) -> (Self, Self) {
        UvRect::split(self)
    }
    fn contained_in(self, other: Self) -> bool {
        UvRect::contained_in(self, other)
    }
    fn reach(self) -> f64 {
        [self.u.1, self.v.0, self.v.1]
            .into_iter()
            .fold(self.u.0.abs(), |m, x| max_bound(m, x.abs()))
    }
    fn finest_at(reach: f64) -> Self {
        let side = (reach.next_down(), reach);
        Self { u: side, v: side }
    }
}

/// The boundary pass's refusal of a wall it cannot evaluate along a side:
/// the same fact as the chart sweep's enclosure refusal, met first.
pub(crate) const SIDE_ENCLOSURE_REFUSED: &str = "the NURBS control-net enclosure refused along a \
     side of the wall — a weight so small that the rational's own denominator underflows to zero";

/// An interval of a boundary curve's parameter — the section lane's
/// cell ([`crate::boundary_section`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ParamSpan {
    /// The interval's ends, in the curve's parameter units.
    pub t: (f64, f64),
}

impl SweepCell for ParamSpan {
    /// A surviving cell at the floor hands back itself: the section
    /// reads the cluster of survivors around each root, not a seed.
    type Seed = ParamSpan;

    fn width(self) -> f64 {
        self.t.1 - self.t.0
    }
    fn seed(self) -> ParamSpan {
        self
    }
    fn split(self) -> (Self, Self) {
        let m = geom::mid_param(self.t.0, self.t.1);
        (Self { t: (self.t.0, m) }, Self { t: (m, self.t.1) })
    }
    fn contained_in(self, o: Self) -> bool {
        o.t.0 <= self.t.0 && self.t.1 <= o.t.1
    }
    fn reach(self) -> f64 {
        max_bound(self.t.0.abs(), self.t.1.abs())
    }
    fn finest_at(reach: f64) -> Self {
        Self {
            t: (reach.next_down(), reach),
        }
    }
}

/// **Root isolation on a boundary curve**: the cells of the floor's
/// parameter interval at the floor that `excluded` does not clear, in
/// ascending order. The same recursion as the two lanes' sweeps, asked
/// for its seeding duty, since a survivor here is where a root may be,
/// not a proof obligation.
///
/// # Errors
///
/// [`SsiError::CellBudget`], and whatever `excluded` refuses.
pub(crate) fn isolate_section(
    floor: SweepFloor<ParamSpan>,
    excluded: impl Fn(ParamSpan) -> Result<bool, SsiError>,
) -> Result<Vec<ParamSpan>, SsiError> {
    let _door = geom_core::steplog::d("isolate_section", "");
    let (_, cells) = sweep(floor, SweepDuty::Seed, excluded)?;
    Ok(cells)
}

/// **Seed generation**, chart lane, against any partner: the centres of
/// the cells of the floor's rectangle that `excluded` does not clear, at
/// the floor, the partner's exclusion handed in: one recursion sweeps
/// every partner's `φ`.
///
/// # Errors
///
/// As [`account_chart_partner`], minus the floor refusal.
pub(crate) fn seed_chart_partner(
    floor: SweepFloor<UvRect>,
    excluded: impl Fn(UvRect) -> Result<bool, SsiError>,
) -> Result<Vec<(f64, f64)>, SsiError> {
    let _door = geom_core::steplog::d("seed_chart_partner", "");
    let (_, seeds) = sweep(floor, SweepDuty::Seed, excluded)?;
    Ok(seeds)
}

/// **The accounting proof**, chart lane, against any partner:
/// the receipt over the floor's rectangle, the partner's exclusion handed
/// in.
///
/// # Errors
///
/// As [`account_r3`], and whatever `excluded` refuses.
pub(crate) fn account_chart_partner(
    (tubes, regions, clear): (&[UvRect], &[UvRect], &[UvRect]),
    floor: SweepFloor<UvRect>,
    excluded: impl Fn(UvRect) -> Result<bool, SsiError>,
) -> Result<Exhaustiveness, SsiError> {
    let _door = geom_core::steplog::d("account_chart_partner", "");
    let duty = SweepDuty::Account {
        tubes,
        regions,
        clear,
    };
    let (tally, _) = sweep(floor, duty, excluded)?;
    Ok(tally.receipt(floor.lane, floor.width()))
}

/// **The regularity sweep**, chart lane, over the one shared [`sweep`]:
/// a cell is excluded where `excluded` reads the partner's `φ` over it,
/// `value`'s enclosure (the partner's form over the cell's box), as past
/// it, and stops where `regular` holds. The first cell neither holds at
/// the floor is handed to `unread`, and the sweep stops there.
///
/// # Errors
///
/// [`SsiError::CellBudget`], and `value`'s refusal.
pub(crate) fn sweep_chart_regular(
    value: impl Fn(UvRect) -> Result<Interval, SsiError>,
    floor: SweepFloor<UvRect>,
    excluded: impl Fn(UvRect, Interval) -> bool,
    regular: &dyn Fn(UvRect) -> bool,
    unread: &dyn Fn(UvRect),
) -> Result<(), SsiError> {
    let _door = geom_core::steplog::d("sweep_chart_regular", "");
    sweep(floor, SweepDuty::Regular { regular, unread }, |cell| {
        let phi = value(cell)?;
        Ok(excluded(cell, phi))
    })?;
    Ok(())
}

/// A box in the NURBS × NURBS lane's ℝ⁴ state space — the pair lane's
/// cell — with each coordinate's chart speed over the faster of the
/// four, `scale`, so its width reads every side in one unit: chart units
/// at the fastest speed, which the lane's floor is stated in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PairCell {
    /// The box.
    pub(crate) b: Box4,
    /// Each coordinate's chart speed over the fastest, in `(0, 1]`.
    pub(crate) scale: [f64; 4],
}

impl SweepCell for PairCell {
    type Seed = [f64; 4];

    fn width(self) -> f64 {
        (0..4).fold(0.0, |w, k| {
            max_bound(w, (self.b.0[k].1 - self.b.0[k].0) * self.scale[k])
        })
    }
    fn seed(self) -> [f64; 4] {
        self.b.0.map(|(a, b)| geom::mid_param(a, b))
    }
    fn split(self) -> (Self, Self) {
        let k = super::four::heaviest(&super::four::ALL_AXES, |k| {
            (self.b.0[k].1 - self.b.0[k].0) * self.scale[k]
        });
        let (lo, hi) = self.b.0[k];
        let m = geom::mid_param(lo, hi);
        let (mut a, mut b) = (self, self);
        a.b.0[k] = (lo, m);
        b.b.0[k] = (m, hi);
        (a, b)
    }
    fn contained_in(self, o: Self) -> bool {
        self.b.contained_in(o.b)
    }
    /// A handed-in row's cover is a chain of boxes, so a cell beside it
    /// may straddle two: the regions hold it together
    /// ([`super::four::covered`]), each region's section certified
    /// pointwise.
    fn covered_by(self, regions: &[Self]) -> bool {
        let boxes: Vec<Box4> = regions.iter().map(|r| r.b).collect();
        let most = geom_core::work::Allowed::fixed(super::four::ACCOUNT_CUTS).limit();
        super::four::covered(self.b, &boxes, most)
    }
    fn reach(self) -> f64 {
        self.b
            .0
            .iter()
            .fold(0.0, |m, &(a, b)| max_bound(m, max_bound(a.abs(), b.abs())))
    }
    fn finest_at(reach: f64) -> Self {
        Self {
            b: Box4([(reach.next_down(), reach); 4]),
            scale: [1.0; 4],
        }
    }
}

impl SweepFloor<PairCell> {
    /// The pair lane's floor over `root`: `meters` divided into chart
    /// units by `speed`, the fastest of the two charts' four speeds.
    ///
    /// # Errors
    ///
    /// [`SsiError::FloorUnresolvable`] as [`SweepFloor::mint`].
    pub(crate) fn pair(
        root: PairCell,
        meters: f64,
        speed: SupSpeed<f64>,
        floor: FloorKind,
    ) -> Result<Self, SsiError> {
        let lane = ExhaustLane::Chart { speed };
        Self::mint(root, lane, floor, meters, speed.to_param(meters))
    }
}

/// **Seed generation**, pair lane: the centres of the cells whose two
/// charts' boxes are not certified apart.
///
/// # Errors
///
/// As [`account_pair`], minus the floor refusal.
pub(crate) fn seed_pair(
    pair: &PairBoxes<'_, f64>,
    floor: SweepFloor<PairCell>,
) -> Result<Vec<[f64; 4]>, SsiError> {
    let _door = geom_core::steplog::d("seed_pair", "");
    let (_, seeds) = sweep_pair(pair, floor, SweepDuty::Seed)?;
    Ok(seeds)
}

/// **The accounting proof**, pair lane: every leaf of the product of the
/// two knot rectangles is excluded — the two charts' boxes over it
/// certified apart — or lies inside one of `tubes`, or inside `regions`
/// together (the handed-in rows' covers and corners' cells, whose boxes
/// a cell may straddle); a cell that is none of these, at the floor, is
/// the typed refusal, `tubes` empty included.
///
/// # Errors
///
/// As [`account_r3`].
pub(crate) fn account_pair(
    pair: &PairBoxes<'_, f64>,
    tubes: &[PairCell],
    regions: &[PairCell],
    floor: SweepFloor<PairCell>,
) -> Result<Exhaustiveness, SsiError> {
    let _door = geom_core::steplog::d("account_pair", "");
    let duty = SweepDuty::Account {
        tubes,
        regions,
        clear: &[],
    };
    let (tally, _) = sweep_pair(pair, floor, duty)?;
    Ok(tally.receipt(floor.lane, floor.width()))
}

/// The pair lane's exclusion rule, over the one shared [`sweep`]: a cell
/// is solution-free when a component of `S₁ − S₂`, enclosed by the two
/// charts' boxes over it ([`PairBoxes::residual_unless`]), excludes
/// zero.
fn sweep_pair(
    pair: &PairBoxes<'_, f64>,
    floor: SweepFloor<PairCell>,
    duty: SweepDuty<'_, PairCell>,
) -> Result<(SweepTally, Vec<[f64; 4]>), SsiError> {
    sweep(floor, duty, |cell| {
        let f = pair.residual_unless(cell.b, |f| f.iter().copied().any(excludes_zero));
        if f.iter().any(|c| !c.is_certified()) {
            return Err(SsiError::UnsupportedCertificate {
                what: "the NURBS control-net enclosure refused over a cell — \
                       a weight so small that the rational's own denominator \
                       underflows to zero",
            });
        }
        Ok(f.into_iter().any(excludes_zero))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom_core::interval::certification::Certification;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, SupSpeed};

    use super::{
        Box3, ExhaustLane, FloorFault, FloorKind, FloorRefusal, SSI_MAX_CELLS, SweepDuty,
        SweepFloor, UvRect, sweep,
    };
    use crate::ssi::SsiError;

    /// **The ℝ³ sweep's refusal arm**, below the pose that guards every
    /// door to it: an operand whose implicit form is no finite number
    /// over the root box (a ring torus so large that its form overflows
    /// the floats, and one placed at NaN) has no ring-computable implicit
    /// enclosure, so the first cell's enclosure is refused and the sweep
    /// says so typed, naming the cause, rather than refining to its cell
    /// budget.
    #[test]
    fn an_operand_no_float_holds_refuses_the_enclosure_typed() {
        use geom::Surface;
        use geom_core::{Point3, Vec3};
        let frame = |x: f64| {
            geom::Frame::new(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let wall = Surface::Cylinder {
            frame: frame(0.03),
            radius: geom::Radius::fixture(0.08, geom_core::Tol::witness()),
        };
        let floor = SweepFloor::r3(
            Box3::around(Point3::new(0.0, 0.0, 0.0), 1.5),
            1e-3,
            FloorKind::Seeding,
        )
        .unwrap();
        for (what_torus, at, (big, small)) in [
            ("overflowing", 0.0, (1e200, 1e199)),
            ("at NaN", f64::NAN, (2.0, 0.5)),
        ] {
            let torus = Surface::Torus {
                frame: frame(at),
                ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
            };
            match super::seed_r3(&wall, &torus, floor) {
                Err(SsiError::UnsupportedCertificate { what }) => {
                    assert!(what.contains("no finite number over a cell"), "{what}");
                    assert!(what.contains("cannot be proved exhausted"), "{what}");
                }
                other => panic!("{what_torus}: expected the enclosure refusal, got {other:?}"),
            }
        }
    }

    /// **Exhaustion over a cone terminates across the apex's plane, and
    /// excludes no cell that holds the section.** Two planes against the
    /// 45° cone about `z`, over a root box holding the apex and both
    /// nappes: `z = 1`, which cuts the circle `ρ = 1`, and `x = 0`, which
    /// holds the axis and cuts the rulings `y = ±z` through the apex.
    /// Every cell the elevation's gate refuses (the apex's plane, the
    /// axis) is decided by the quadric's sign or the plane's, so seeding
    /// ends; the seeds lie on the section and reach every part of it:
    /// each eighth of the circle, each of the four rays, and the apex,
    /// whose cells only the quadric reads. Red with the cone off the
    /// roster (`WrongLane`), with exclusion reading the gated elevation
    /// (its first cell straddles the apex's plane and refuses), or with a
    /// quadric that excludes a cell of the section.
    #[test]
    fn a_cone_sweep_ends_across_its_apex_plane() {
        use geom_core::{Point3, Vec3};
        let cone = crate::ssi::enclose::tests::cone(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            core::f64::consts::FRAC_PI_4,
        );
        let plane = |o: [f64; 3], n: Vec3<f64>, x: Vec3<f64>| geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(o[0], o[1], o[2]), n, x),
        };
        let seeds = |cut: &geom::Surface<f64>| {
            let floor = SweepFloor::r3(
                Box3::around(Point3::new(0.0, 0.0, 0.0), 1.25),
                5e-2,
                FloorKind::Seeding,
            )
            .unwrap();
            match super::seed_r3(&cone, cut, floor) {
                Ok(seeds) => seeds,
                Err(e) => panic!("the sweep ends, not {e:?}"),
            }
        };
        let circle = seeds(&plane(
            [0.0, 0.0, 1.0],
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ));
        let mut eighths = [false; 8];
        for p in &circle {
            let rho = p.x.hypot(p.y);
            assert!(
                (rho - 1.0).abs() < 0.1 && (p.z - 1.0).abs() < 0.1,
                "a seed off the circle: {p:?}"
            );
            let turn = p.y.atan2(p.x).rem_euclid(core::f64::consts::TAU);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let k = ((turn / core::f64::consts::TAU * 8.0) as usize).min(7);
            eighths[k] = true;
        }
        assert!(
            eighths.iter().all(|&e| e),
            "an eighth of the circle is unseeded: {eighths:?}"
        );
        let rulings = seeds(&plane(
            [0.0; 3],
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ));
        let mut rays = [false; 4];
        let mut apex = false;
        for p in &rulings {
            assert!(
                p.x.abs() < 0.1 && (p.y.abs() - p.z.abs()).abs() < 0.15,
                "a seed off the rulings: {p:?}"
            );
            // The eight floor cells about the apex are the only ones
            // within this of it, and each is off the gate (its `h`
            // reaches zero), so only the quadric reads them.
            if (*p - Point3::origin()).norm() < 0.05 {
                apex = true;
            } else if p.y.abs().max(p.z.abs()) > 0.5 {
                rays[usize::from(p.y > 0.0) + 2 * usize::from(p.z > 0.0)] = true;
            }
        }
        assert!(apex, "the apex is unseeded: {rulings:?}");
        assert!(rays.iter().all(|&r| r), "a ray is unseeded: {rays:?}");
    }

    fn unit_square() -> UvRect {
        UvRect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        }
    }

    fn refusal(r: Result<impl core::fmt::Debug, SsiError>) -> FloorRefusal {
        match r {
            Err(SsiError::FloorUnresolvable(r)) => r,
            other => panic!("expected the floor door to refuse, got {other:?}"),
        }
    }

    /// Seed the corner nearest `reach` by excluding every cell that does
    /// not hold it, so the sweep refines toward the domain's largest
    /// coordinate and nowhere else: what it does there is all it does.
    fn corner_sweep<C: super::SweepCell + core::fmt::Debug>(
        floor: SweepFloor<C>,
        holds_corner: impl Fn(C) -> bool,
    ) -> Result<usize, SsiError> {
        sweep(floor, SweepDuty::Seed, |cell| Ok(!holds_corner(cell))).map(|(t, _)| {
            assert!((t.examined as usize) < SSI_MAX_CELLS);
            t.examined as usize
        })
    }

    /// **The door's boundary is exact, on both lanes.** At the domain's
    /// largest coordinate the finest cell bisection cuts is two
    /// adjacent floats, and its split returns the cell itself. A floor
    /// of that cell's width (as the lane measures widths) is minted,
    /// and the sweep refining toward that corner stops there in a few
    /// hundred cells. One ulp of floor narrower is refused by name, and
    /// the same sweep handed it past the door spins to the cell budget,
    /// which is the wrong diagnosis the door exists to replace.
    #[test]
    fn the_floor_door_refuses_exactly_the_floors_bisection_cannot_reach() {
        // Chart lane: `[0, 1]²`, whose finest cell at `1` is
        // `1 − next_down(1)` wide. A unit speed makes metres chart units.
        let gap = 1.0 - 1.0f64.next_down();
        let speed = SupSpeed::new(1.0);
        let at = SweepFloor::chart(unit_square(), gap, speed, FloorKind::Accounting).unwrap();
        let holds = |c: UvRect| c.u.1 == 1.0 && c.v.1 == 1.0;
        let cells = corner_sweep(at, holds).unwrap();
        assert!(
            cells < 1_000,
            "the chart sweep stops at the minted floor: {cells}"
        );
        let below = gap.next_down();
        let r = refusal(SweepFloor::chart(
            unit_square(),
            below,
            speed,
            FloorKind::Accounting,
        ));
        assert_eq!(
            r.fault,
            FloorFault::BelowResolution {
                resolution: gap,
                reach: 1.0
            }
        );
        let forced = SweepFloor { width: below, ..at };
        assert!(
            matches!(
                corner_sweep(forced, holds),
                Err(SsiError::CellBudget { .. })
            ),
            "past the door, one ulp under the boundary, the budget answers"
        );

        // ℝ³ lane: a box reaching `1e8`, where a cell of two adjacent
        // floats is `next_up(ulp)` wide, because `Interval::width`
        // rounds its difference up.
        let reach = 1.0e8f64;
        let side = Interval::from_bounds(reach - 1.0, reach);
        let root = Box3 {
            x: side,
            y: side,
            z: side,
        };
        let finest = Interval::from_bounds(reach.next_down(), reach).width();
        assert_eq!(finest, (reach - reach.next_down()).next_up());
        let at = SweepFloor::r3(root, finest, FloorKind::Accounting).unwrap();
        let holds = |c: Box3| c.x.hi() == reach && c.y.hi() == reach && c.z.hi() == reach;
        let cells = corner_sweep(at, holds).unwrap();
        assert!(
            cells < 1_000,
            "the ℝ³ sweep stops at the minted floor: {cells}"
        );
        let r = refusal(SweepFloor::r3(root, finest.next_down(), FloorKind::Seeding));
        assert_eq!(
            r.fault,
            FloorFault::BelowResolution {
                resolution: finest,
                reach
            }
        );
        let forced = SweepFloor {
            width: finest.next_down(),
            ..at
        };
        assert!(
            matches!(
                corner_sweep(forced, holds),
                Err(SsiError::CellBudget { .. })
            ),
            "past the door, one ulp under the boundary, the budget answers"
        );
    }

    /// **A floor that is not a positive finite width refuses, by why.**
    /// A metre floor of zero, below zero, NaN or `∞` is the caller's
    /// knobs; a metre floor that is a length but divides by a tiny
    /// chart speed to `∞` is the wall's scale.
    #[test]
    fn a_floor_that_is_no_width_refuses_by_its_fault() {
        let speed = SupSpeed::new(1.0);
        for meters in [0.0, -1.0e-9, f64::NAN, f64::INFINITY] {
            let r = refusal(SweepFloor::chart(
                unit_square(),
                meters,
                speed,
                FloorKind::Seeding,
            ));
            assert_eq!(r.fault, FloorFault::NotALength, "{meters:e}");
            assert!(
                r.ending(crate::recourse::Reading::Build)
                    .contains("floor scale"),
                "{meters:e}: the caller's knobs"
            );
        }
        let r = refusal(SweepFloor::chart(
            unit_square(),
            1.0,
            SupSpeed::new(1.0e-320),
            FloorKind::Seeding,
        ));
        assert_eq!(r.fault, FloorFault::Overflows);
        assert!(r.width.is_infinite() && r.meters == 1.0, "{r:?}");
        // A root with a refused side or an infinite one has no reach to
        // resolve against: never "move the geometry nearer the origin".
        let side = Interval::from_bounds(0.0, 1.0);
        for bad in [
            Interval::refused(),
            Interval::from_bounds(0.0, f64::INFINITY),
        ] {
            let root = Box3 {
                x: side,
                y: bad,
                z: side,
            };
            let r = refusal(SweepFloor::r3(root, 1.0e-9, FloorKind::Accounting));
            assert_eq!(r.fault, FloorFault::DomainUnreadable, "{bad:?}");
            let ending = r.ending(crate::recourse::Reading::Build);
            assert!(!ending.contains("nearer the origin"), "{ending}");
        }
    }

    /// **The refusal names the rate, through the chart-length spelling**,
    /// starting from the caller's own metres: `1e-9 m` at a certified
    /// chart speed of `1e150` is `1e-159` chart units, below the
    /// `[0, 1]` domain's resolution.
    #[test]
    fn the_floor_refusal_names_the_rate_that_crossed_it() {
        let r = refusal(SweepFloor::chart(
            unit_square(),
            1.0e-9,
            SupSpeed::new(1.0e150),
            FloorKind::Accounting,
        ));
        assert!(matches!(r.lane, ExhaustLane::Chart { .. }));
        let shown = r.to_string();
        assert_eq!(
            shown,
            format!(
                "the accounting floor 1e-9 m is {:e} chart units at a certified chart speed \
                 of 1e150 m per chart unit, which the domain cannot resolve: where it reaches \
                 1e0 chart units from zero its finest cell is {:e} chart units wide",
                1.0e-9 / 1.0e150,
                1.0 - 1.0f64.next_down()
            )
        );
    }

    /// **A refused axis keeps a cell's width unreadable.** The sweep
    /// stops refining at `width <= floor`, so a width that dropped the
    /// refused axis would read a cell as floor-sized on the two axes it
    /// can read. On the chart lane a NaN side is the same case.
    #[test]
    fn a_refused_side_makes_the_cell_width_nan() {
        let side = Interval::from_bounds(0.0, 1.0);
        for i in 0..3 {
            let mut axes = [side; 3];
            axes[i] = Interval::refused();
            let cell = Box3 {
                x: axes[0],
                y: axes[1],
                z: axes[2],
            };
            assert!(cell.width().is_nan(), "axis {i}: {}", cell.width());
        }
        for cell in [
            UvRect {
                u: (0.0, f64::NAN),
                v: (0.0, 1.0),
            },
            UvRect {
                u: (0.0, 1.0),
                v: (f64::NAN, 1.0),
            },
        ] {
            assert!(cell.width().is_nan(), "{cell:?}");
        }
    }

    /// **The torus's exclusion stays tight on a thin torus.** A sphere
    /// of radius `0.15` crossing a torus `R = 1, r = 0.1` (`R/r = 10`) is
    /// swept for seeds to a 512th of the root's width. The torus's
    /// mean-value enclosure examines about 6.8k cells there; the direct
    /// quartic `A² − 4R²ρ²`, which treats its two dependent terms as
    /// independent, examined 67k, and a sweep to the accounting floor
    /// scales that ratio by the depth. Every point of the section lies
    /// within a floor cell's half-diagonal of a seed: no cell holding it
    /// was excluded.
    #[test]
    fn a_thin_torus_excludes_tightly_and_keeps_its_section() {
        use geom::Surface;
        use geom_core::{Point3, Vec3};
        let (big, small) = (1.0, 0.1);
        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let (c, rs) = (Point3::new(1.0, 0.0, 0.1), 0.15);
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(c, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(rs, geom_core::Tol::witness()),
        };
        let root = Box3::around(Point3::origin(), big + small);
        let floor = root.width() / 512.0;
        let at = SweepFloor::r3(root, floor, FloorKind::Seeding).unwrap();
        let (tally, seeds) = super::sweep_r3(&torus, &sphere, at, SweepDuty::Seed).unwrap();
        assert!(
            tally.examined < 12_000,
            "the torus's exclusion has loosened: {} cells examined",
            tally.examined
        );
        let point = |u: f64, v: f64| {
            let rho = big + small * v.cos();
            Point3::new(rho * u.cos(), rho * u.sin(), small * v.sin())
        };
        let mut found = 0;
        for i in 0..400 {
            let u = -0.3 + 0.6 * f64::from(i) / 400.0;
            let gap = |v: f64| (point(u, v) - c).norm() - rs;
            for j in 0..64 {
                let (mut v0, mut v1) = (
                    core::f64::consts::TAU * f64::from(j) / 64.0,
                    core::f64::consts::TAU * f64::from(j + 1) / 64.0,
                );
                if gap(v0) * gap(v1) > 0.0 {
                    continue;
                }
                for _ in 0..60 {
                    let m = 0.5 * (v0 + v1);
                    if gap(v0) * gap(m) <= 0.0 {
                        v1 = m
                    } else {
                        v0 = m
                    }
                }
                let p = point(u, v0);
                found += 1;
                assert!(
                    seeds.iter().any(|s| (*s - p).norm() <= floor),
                    "the section point {p:?} lies in no surviving cell"
                );
            }
        }
        assert!(found > 400, "the fixture crosses: {found} section points");
    }
}
