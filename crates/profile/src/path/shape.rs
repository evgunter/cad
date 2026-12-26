//! **A chain's shape, with values erased**: the walk over its verbs,
//! target forms and arc modes, the refusals its step order earns at
//! every value, and its [`Schedule`]: the pieces that structure can
//! draw, the step that fills each, and which of their joints it
//! constructs onto one carrier.
//!
//! A replay ([`super::program::replay`]) answers these at one set
//! of values, and refuses where those values do; the shape answers what
//! no value moves. Its input, [`StepForm`], holds no number: a step's
//! verb, the form of each target ([`TargetKind`]), the mode of each arc
//! spec ([`ArcMode`]) with its side or sense, and a `circle_split`'s
//! written count.
//!
//! Legality is the transition table's ([`Verb::states`],
//! [`arc_specs_at`]); the state each row lands in, what it emits, and
//! the structural facts the replay's order refusals read
//! ([`super::order`]) are stated per row below. That they are the
//! replay's is held cell by cell against it (`tests/arc_spec_census.rs`)
//! and over random chains (`tests/chain_shape_random.rs`).

use super::CoordinateAxis;
use super::order::{self, OrderFault};
use super::program::{ArcData, ArcMode, PenAt, Step, TargetKind, TipState, Verb, arc_specs_at};
use super::schedule::{Schedule, Scheduled, Settles};
use super::verbs::ArcSide;
use super::{FilletFrom, FilletTo};
use crate::ArcSweep;
use crate::structure::{Piece, PieceRole, RoleList, carrier_pieces};
use crate::{Real, Refused, Vocabulary};

/// **A target form a [`StepForm`] can carry**: the kernel's own
/// [`TargetKind`], or a caller's richer form (an editor's trace
/// crossing) that names the kernel target it lowers to.
pub trait FormTarget: Copy {
    /// The kernel's target form this one lowers to.
    fn kernel(self) -> TargetKind;
}

impl FormTarget for TargetKind {
    fn kernel(self) -> Self {
        self
    }
}

/// **A caller's step the kernel has no verb for**, which it walks as
/// the verb it lowers to ([`StepForm::Lowered`]). The kernel's own
/// forms hold none ([`core::convert::Infallible`]).
pub trait FormLowered: Copy {
    /// The kernel verb this step lowers to.
    fn verb(self) -> Verb;
}

impl FormLowered for core::convert::Infallible {
    fn verb(self) -> Verb {
        match self {}
    }
}

/// **An arc spec, values erased**: its mode, its target's form, and the
/// structural tags its mode carries (a side, a travel sense).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArcForm<K = TargetKind> {
    /// `Radius`, and the side its centre sits on.
    Radius(ArcSide),
    /// `Bulge`, and its target.
    Bulge(K),
    /// `Via`, and its target.
    Via(K),
    /// `Center`, its travel sense and its target.
    Center(ArcSweep, K),
    /// `Sweep`, and the side its centre sits on.
    Sweep(ArcSide),
    /// `ArcLen`, and the side its centre sits on.
    ArcLen(ArcSide),
    /// `End`, and its target.
    End(K),
}

impl<K: Copy> ArcForm<K> {
    /// The spec's mode.
    #[must_use]
    pub const fn mode(self) -> ArcMode {
        match self {
            Self::Radius(_) => ArcMode::Radius,
            Self::Bulge(_) => ArcMode::Bulge,
            Self::Via(_) => ArcMode::Via,
            Self::Center(..) => ArcMode::Center,
            Self::Sweep(_) => ArcMode::Sweep,
            Self::ArcLen(_) => ArcMode::ArcLen,
            Self::End(_) => ArcMode::End,
        }
    }

    /// Its target's form, `None` for the endpoint-free modes.
    #[must_use]
    pub const fn target(self) -> Option<K> {
        match self {
            Self::Bulge(t) | Self::Via(t) | Self::Center(_, t) | Self::End(t) => Some(t),
            Self::Radius(_) | Self::Sweep(_) | Self::ArcLen(_) => None,
        }
    }

    /// This spec with its target's form mapped by `f`.
    #[must_use]
    pub fn map<L>(self, f: impl FnOnce(K) -> L) -> ArcForm<L> {
        match self {
            Self::Radius(s) => ArcForm::Radius(s),
            Self::Bulge(t) => ArcForm::Bulge(f(t)),
            Self::Via(t) => ArcForm::Via(f(t)),
            Self::Center(w, t) => ArcForm::Center(w, f(t)),
            Self::Sweep(s) => ArcForm::Sweep(s),
            Self::ArcLen(s) => ArcForm::ArcLen(s),
            Self::End(t) => ArcForm::End(f(t)),
        }
    }
}

impl<T: Real> From<&ArcData<T>> for ArcForm {
    fn from(spec: &ArcData<T>) -> Self {
        match spec {
            ArcData::Radius { side, .. } => Self::Radius(*side),
            ArcData::Bulge { target, .. } => Self::Bulge(target.kind()),
            ArcData::Via { target, .. } => Self::Via(target.kind()),
            ArcData::Center {
                winding, target, ..
            } => Self::Center(*winding, target.kind()),
            ArcData::Sweep { side, .. } => Self::Sweep(*side),
            ArcData::ArcLen { side, .. } => Self::ArcLen(*side),
            ArcData::End { target } => Self::End(target.kind()),
        }
    }
}

/// **The side a `fillet_one` leaves the tip along, values erased.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FromForm<K = TargetKind> {
    /// The ray along the bound bearing.
    Ahead,
    /// An arc the step draws.
    Arc(ArcForm<K>),
}

/// **The side a `fillet_one` arrives on, values erased.**
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToForm<K = TargetKind> {
    /// `Line::along` a pose.
    Along,
    /// `Line::ends_at`, and where it ends.
    EndsAt(K),
    /// `Arc::center`, its travel sense and where it ends.
    Center(ArcSweep, K),
    /// `Arc::radius`, and the side its centre sits on.
    Radius(ArcSide),
    /// `Arc::via`, and where it ends.
    Via(K),
}

impl<K> FromForm<K> {
    fn map<L>(self, f: impl FnOnce(K) -> L) -> FromForm<L>
    where
        K: Copy,
    {
        match self {
            Self::Ahead => FromForm::Ahead,
            Self::Arc(spec) => FromForm::Arc(spec.map(f)),
        }
    }
}

impl<K> ToForm<K> {
    fn map<L>(self, f: impl FnOnce(K) -> L) -> ToForm<L> {
        match self {
            Self::Along => ToForm::Along,
            Self::EndsAt(t) => ToForm::EndsAt(f(t)),
            Self::Center(w, t) => ToForm::Center(w, f(t)),
            Self::Radius(s) => ToForm::Radius(s),
            Self::Via(t) => ToForm::Via(f(t)),
        }
    }
}

impl ToForm {
    /// Where the arrival ends.
    fn target(self) -> TargetKind {
        match self {
            Self::Along | Self::Radius(_) => TargetKind::Point,
            Self::EndsAt(target) | Self::Center(_, target) | Self::Via(target) => target,
        }
    }

    /// Whether the arrival reads the direction the chain left its entry
    /// along: every declared tangent seam does, the seam fillet's among
    /// them. The first side has then to be another step's (PATHS-DESIGN
    /// §1b).
    pub(super) fn reads_the_start(self) -> bool {
        self.target() == TargetKind::StartArriving
    }

    /// The kind of the run it draws from the fillet's arc to its end,
    /// `None` where it ends at the arc.
    fn run_out(self) -> Option<Seg> {
        match self {
            Self::Along => None,
            Self::EndsAt(_) => Some(Seg::Straight),
            Self::Center(..) | Self::Radius(_) | Self::Via(_) => Some(Seg::Arc),
        }
    }
}

impl<T: Real> From<&FilletFrom<T>> for FromForm {
    fn from(from: &FilletFrom<T>) -> Self {
        match from {
            FilletFrom::Ahead => Self::Ahead,
            FilletFrom::Arc(spec) => Self::Arc(spec.into()),
        }
    }
}

impl<T: Real> From<&FilletTo<T>> for ToForm {
    fn from(to: &FilletTo<T>) -> Self {
        match to {
            FilletTo::Along(_) => Self::Along,
            FilletTo::EndsAt(end) => Self::EndsAt(end.kind()),
            FilletTo::Center {
                winding, target, ..
            } => Self::Center(*winding, target.kind()),
            FilletTo::Radius { side, .. } => Self::Radius(*side),
            FilletTo::Via { end, .. } => Self::Via(end.kind()),
        }
    }
}

/// **One step, values erased**: its verb and the structural tags it
/// carries (target forms, arc modes, sides, senses, a split's count),
/// which is what [`chain_shape`] reads, and all it can. `K` is the
/// target form and `X` a caller's step with no kernel verb: the kernel
/// itself walks `StepForm<TargetKind>`, and a caller with a richer
/// vocabulary (the editor's traced steps) holds its own `K` and `X` and
/// lowers them ([`StepForm::lower`]). One form, so the value-erased
/// address of a step and the walk's input cannot drift apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepForm<K = TargetKind, X = core::convert::Infallible> {
    /// `start`.
    Start,
    /// `at`.
    At,
    /// `angle`.
    Angle,
    /// `toward`.
    Toward,
    /// `tangent`.
    Tangent,
    /// `cusp`.
    Cusp,
    /// `turn`.
    Turn,
    /// `line`.
    Line,
    /// `line_to`.
    LineTo(K),
    /// `line_to` a written coordinate, and which one.
    LineToCoordinate(CoordinateAxis),
    /// `arc_to`.
    ArcTo(ArcForm<K>),
    /// `ellipse_to`, its winding and its target.
    EllipseTo(ArcSweep, K),
    /// `arc_onto`.
    ArcOnto(K),
    /// `fillet`.
    Fillet,
    /// `fillet_arc`, and its arrival spec.
    FilletArc(ArcForm<K>),
    /// `arc_fillet`, and its incoming spec.
    ArcFillet(ArcForm<K>),
    /// `arc_fillet_arc`, its incoming spec and its arrival spec.
    ArcFilletArc(ArcForm<K>, ArcForm<K>),
    /// `fillet_one`, the side it leaves along and the side it arrives on.
    FilletOne(FromForm<K>, ToForm<K>),
    /// `to(anchor)`, the far-end anchor.
    FarEndTo,
    /// `to(Start)`, the seam-fillet close.
    CloseTo,
    /// `circle`.
    Circle,
    /// `circle_split`, and its written count.
    CircleSplit {
        /// The count.
        n: usize,
    },
    /// `ellipse`.
    Ellipse,
    /// `rectangle`.
    Rectangle,
    /// A caller's step with no kernel verb, walked as the verb it
    /// lowers to.
    Lowered(X),
}

impl<K: Copy, X: FormLowered> StepForm<K, X> {
    /// The verb this step names, a lowered step's the one it lowers to.
    #[must_use]
    pub fn verb(self) -> Verb {
        match self {
            Self::Start => Verb::Start,
            Self::At => Verb::At,
            Self::Angle => Verb::Angle,
            Self::Toward => Verb::Toward,
            Self::Tangent => Verb::Tangent,
            Self::Cusp => Verb::Cusp,
            Self::Turn => Verb::Turn,
            Self::Line => Verb::Line,
            Self::LineTo(_) => Verb::LineTo,
            Self::LineToCoordinate(_) => Verb::LineToCoordinate,
            Self::ArcTo(_) => Verb::ArcTo,
            Self::EllipseTo(..) => Verb::EllipseTo,
            Self::ArcOnto(_) => Verb::ArcOnto,
            Self::Fillet => Verb::Fillet,
            Self::FilletArc(_) => Verb::FilletArc,
            Self::ArcFillet(_) => Verb::ArcFillet,
            Self::ArcFilletArc(..) => Verb::ArcFilletArc,
            Self::FilletOne(..) => Verb::FilletOne,
            Self::FarEndTo => Verb::FarEndTo,
            Self::CloseTo => Verb::CloseTo,
            Self::Circle => Verb::Circle,
            Self::CircleSplit { .. } => Verb::CircleSplit,
            Self::Ellipse => Verb::Ellipse,
            Self::Rectangle => Verb::Rectangle,
            Self::Lowered(x) => x.verb(),
        }
    }

    /// How many pieces a complete-loop form draws; `0` for every other
    /// step, whose roles are not indexed ([`carrier_pieces`]).
    #[must_use]
    pub fn pieces(self) -> u32 {
        let n = match self {
            Self::CircleSplit { n } => n,
            _ => 0,
        };
        carrier_pieces(self.verb(), n)
    }

    /// The roles this step may draw: its verb's list, but for a
    /// `fillet_one` that ends at its arc, which draws no run out.
    #[must_use]
    pub fn roles(self) -> RoleList {
        match self {
            Self::FilletOne(_, ToForm::Along) => RoleList::Fillet,
            _ => RoleList::of(self.verb()),
        }
    }

    /// Whether this step may draw `role` ([`RoleList::admits`]).
    #[must_use]
    pub fn admits(self, role: PieceRole) -> bool {
        self.roles().admits(role, self.pieces())
    }

    /// Its arc specs, in the step's field order.
    #[must_use]
    pub fn specs(self) -> Vec<ArcForm<K>> {
        match self {
            Self::ArcTo(a)
            | Self::FilletArc(a)
            | Self::ArcFillet(a)
            | Self::FilletOne(FromForm::Arc(a), _) => vec![a],
            Self::ArcFilletArc(a, b) => vec![a, b],
            _ => Vec::new(),
        }
    }

    /// **This step in another vocabulary**: each target form mapped by
    /// `target`, a lowered step by `lowered`.
    #[must_use]
    pub fn lower<L: Copy, Y>(
        self,
        target: impl Fn(K) -> L,
        lowered: impl FnOnce(X) -> StepForm<L, Y>,
    ) -> StepForm<L, Y> {
        match self {
            Self::Start => StepForm::Start,
            Self::At => StepForm::At,
            Self::Angle => StepForm::Angle,
            Self::Toward => StepForm::Toward,
            Self::Tangent => StepForm::Tangent,
            Self::Cusp => StepForm::Cusp,
            Self::Turn => StepForm::Turn,
            Self::Line => StepForm::Line,
            Self::LineTo(t) => StepForm::LineTo(target(t)),
            Self::LineToCoordinate(axis) => StepForm::LineToCoordinate(axis),
            Self::ArcTo(a) => StepForm::ArcTo(a.map(&target)),
            Self::EllipseTo(w, t) => StepForm::EllipseTo(w, target(t)),
            Self::ArcOnto(t) => StepForm::ArcOnto(target(t)),
            Self::Fillet => StepForm::Fillet,
            Self::FilletArc(a) => StepForm::FilletArc(a.map(&target)),
            Self::ArcFillet(a) => StepForm::ArcFillet(a.map(&target)),
            Self::ArcFilletArc(a, b) => StepForm::ArcFilletArc(a.map(&target), b.map(&target)),
            Self::FilletOne(from, to) => StepForm::FilletOne(from.map(&target), to.map(&target)),
            Self::FarEndTo => StepForm::FarEndTo,
            Self::CloseTo => StepForm::CloseTo,
            Self::Circle => StepForm::Circle,
            Self::CircleSplit { n } => StepForm::CircleSplit { n },
            Self::Ellipse => StepForm::Ellipse,
            Self::Rectangle => StepForm::Rectangle,
            Self::Lowered(x) => lowered(x),
        }
    }
}

impl<T: Real> Step<T> {
    /// **This step with its values erased.**
    #[must_use]
    pub fn form(&self) -> StepForm {
        match self {
            Self::Start(_) => StepForm::Start,
            Self::At(_) => StepForm::At,
            Self::Angle(_) => StepForm::Angle,
            Self::Toward { .. } => StepForm::Toward,
            Self::Tangent => StepForm::Tangent,
            Self::Cusp => StepForm::Cusp,
            Self::Turn(_) => StepForm::Turn,
            Self::Line(_) => StepForm::Line,
            Self::LineTo(t) => StepForm::LineTo(t.kind()),
            Self::LineToCoordinate { axis, .. } => StepForm::LineToCoordinate(*axis),
            Self::ArcTo(spec) => StepForm::ArcTo(spec.into()),
            Self::EllipseTo {
                winding, target, ..
            } => StepForm::EllipseTo(*winding, target.kind()),
            Self::ArcOnto(t) => StepForm::ArcOnto(t.kind()),
            Self::Fillet { .. } => StepForm::Fillet,
            Self::FilletArc { spec, .. } => StepForm::FilletArc(spec.into()),
            Self::ArcFillet { spec, .. } => StepForm::ArcFillet(spec.into()),
            Self::ArcFilletArc { spec, spec2, .. } => {
                StepForm::ArcFilletArc(spec.into(), spec2.into())
            }
            Self::FilletOne { from, to, .. } => StepForm::FilletOne(from.into(), to.into()),
            Self::FarEndTo(_) => StepForm::FarEndTo,
            Self::CloseTo => StepForm::CloseTo,
            Self::Circle { .. } => StepForm::Circle,
            Self::CircleSplit { n, .. } => StepForm::CircleSplit { n: *n },
            Self::Ellipse { .. } => StepForm::Ellipse,
            Self::Rectangle { .. } => StepForm::Rectangle,
        }
    }
}

/// **Where a chain's shape refuses**: at `step`, with the tip in
/// `state` (`step` one past the last for a chain that does not close).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShapeFault {
    /// The step the walk stopped at.
    pub step: usize,
    /// The tip's lattice state there.
    pub state: TipState,
    /// What is wrong.
    pub kind: ShapeFaultKind,
}

/// What a [`ShapeFault`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShapeFaultKind {
    /// The table has no row for `verb` at the state, or its arc spec a
    /// form the row does not take; `None` for a chain that ends without
    /// closing.
    Lattice {
        /// The step's verb.
        verb: Option<Verb>,
    },
    /// The row takes the step, and the replay refuses its order at
    /// every value.
    Order(OrderFault),
}

impl ShapeFault {
    /// The lattice sentence for a [`ShapeFaultKind::Lattice`] fault
    /// ([`Refused`]); `None` for an order fault, whose sentence is its
    /// own ([`OrderFault`]'s `Display`).
    #[must_use]
    pub fn refused(self, vocabulary: Vocabulary) -> Option<Refused> {
        match self.kind {
            ShapeFaultKind::Lattice { verb } => Some(self.state.refused(verb, vocabulary)),
            ShapeFaultKind::Order(_) => None,
        }
    }
}

/// **What a chain's structure draws, and the states it walks**.
///
/// The pieces are the [`Schedule`]'s: a piece absent from it is absent
/// at every value, since its step's verb has no such role, or a
/// `circle_split` count leaves it out. A straight arrival's run is no
/// piece of its fillet's: the step that draws that segment names it. A
/// piece present is drawn at the values where every fillet's runs fit
/// with length to spare, and may go undrawn at others (a run that fits
/// `Zero`). Whether the chain replays at any value at all is geometry's
/// question, not the shape's.
///
/// A piece continues the one before it ([`Self::continues`]) where the
/// step order constructs it onto that piece's carrier: a straight
/// segment departing along a straight segment's own ray (a straight
/// continuation, a station kept on a side, a fillet's run in after its
/// leg), a straight close declared to arrive tangent onto a straight
/// first piece, every station of a `circle` or a `circle_split`, and
/// both joints of a loop of two arcs whose closing arc leaves the first
/// along its own tangent, by `.tangent()`. Every other joint is a
/// corner at generic values: no verb reads an incoming arc's circle
/// but that closer, and a `line_to` from a point computes its
/// direction, so two pieces on one carrier there is a coincidence of
/// values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainShape {
    /// Per written step, what it fills and settles.
    pub schedule: Schedule,
    /// The tip's state before each step, in step order.
    pub entered: Vec<TipState>,
    /// Per piece, whether it is straight: a line or a side a fillet
    /// trims a line to, where every other is an arc.
    pub straight: Vec<bool>,
}

impl ChainShape {
    /// The pieces, in the order the chain emits their segments.
    #[must_use]
    pub fn pieces(&self) -> Vec<Piece> {
        self.schedule.pieces()
    }

    /// Per piece, whether it continues the carrier of the piece before
    /// it (the last, for a loop's first) by construction.
    #[must_use]
    pub fn continues(&self) -> Vec<bool> {
        self.schedule.continues()
    }
}

/// The kind of segment an emission is, which is all the order refusals
/// and the carrier continuations read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seg {
    Straight,
    Arc,
    /// An ellipse arc: curved as an arc is, and on no circle, so no
    /// closing arc continues it.
    Ellipse,
}

/// **An open corner**: a fillet opened and awaiting the step that fixes
/// its arrival, its step, the kind of its run in, and whether the run in
/// departs along the incoming segment's own ray.
#[derive(Clone, Copy, Debug)]
struct Opened {
    step: usize,
    run_in: Seg,
    along: bool,
}

/// **Fills a later step makes for an earlier owner**, pending. At most
/// one is pending at a time ([`Walk::defer`]).
#[derive(Clone, Copy, Debug)]
enum Pending {
    /// An open corner, filled at the step that resolves it
    /// ([`Walk::resolve`]).
    Corner(Opened),
    /// A fused verb's fillet and its authored arrival arc, filled at the
    /// step that lands the arrival at a leg end or closes it
    /// ([`Walk::land`]).
    Arrival(Opened),
    /// An `arc_onto`'s leg, filled at its director ([`Walk::land`]).
    Onto(usize),
}

/// The walk's record: what it has scheduled, and the structural facts
/// the order refusals read.
#[derive(Clone, Debug)]
struct Walk {
    schedule: Schedule,
    /// Per piece scheduled, whether it is straight.
    straight: Vec<bool>,
    /// The step being walked.
    at: usize,
    /// The first step whose values bind the pen since the last fill.
    since: usize,
    /// The first piece, and its fill's window.
    head: Option<(Piece, Vec<usize>)>,
    /// How many pieces are scheduled.
    filled: usize,
    first: Option<Seg>,
    last: Option<Seg>,
    /// Whether the seam continues the first piece's carrier.
    seam_continues: bool,
    /// Whether the director that bound the tip's heading was
    /// `.tangent()`, which keeps the incoming segment's own ray.
    tangent: bool,
    pending: Option<Pending>,
    /// Whether a binder resolved the last fillet and nothing has been
    /// drawn since: its straight arrival runs on from the arc's
    /// tangent point to the bound point, and the next segment leaves
    /// from the arc's end ([`order::arc_leg_leaves_no_bound_arrival`]).
    bound_arrival: bool,
    /// Whether an `arc_onto(Start)` awaiting its director had a leg
    /// drawn before its own.
    onto_start_drawn: bool,
}

impl Walk {
    fn new() -> Self {
        Self {
            schedule: Schedule::default(),
            straight: Vec::new(),
            at: 0,
            since: 0,
            head: None,
            filled: 0,
            first: None,
            last: None,
            seam_continues: false,
            tangent: false,
            pending: None,
            bound_arrival: false,
            onto_start_drawn: false,
        }
    }

    /// The window of an item settled at the current step: the binders
    /// since the last fill, through this step.
    fn window(&self) -> Vec<usize> {
        (self.since..=self.at).collect()
    }

    /// A step done: one that filled a piece starts the pen anew.
    fn done(&mut self, filled: bool) {
        if filled {
            self.since = self.at + 1;
        }
    }

    /// Schedules `settles` at the current step.
    fn settle(&mut self, settles: Settles, window: Vec<usize>) {
        self.schedule.push(
            self.at,
            Scheduled {
                settles,
                window,
                trails: false,
            },
        );
    }

    /// Fills `piece`, of kind `seg`, at the current step, and settles the joint where
    /// it starts; a chain's first piece's is the seam, settled at the
    /// close.
    fn fill(&mut self, piece: Piece, seg: Seg, continues: bool) {
        self.straight.push(seg == Seg::Straight);
        let window = self.window();
        self.schedule.push(
            self.at,
            Scheduled {
                settles: Settles::Fill(piece),
                window: window.clone(),
                trails: core::mem::take(&mut self.bound_arrival),
            },
        );
        if self.head.is_some() {
            self.settle(
                Settles::Joint {
                    at: piece,
                    continues,
                },
                window,
            );
        } else {
            self.head = Some((piece, window));
        }
        self.filled += 1;
    }

    /// A segment `piece` draws; `along` where it departs along the
    /// tip's own ray, so a straight segment continues a straight one
    /// before it.
    fn emit(&mut self, piece: Piece, seg: Seg, along: bool) {
        self.first.get_or_insert(seg);
        let continues = along && seg == Seg::Straight && self.last == Some(Seg::Straight);
        self.last = Some(seg);
        self.fill(piece, seg, continues);
    }

    fn leg(&mut self, step: usize, seg: Seg, along: bool) {
        self.emit(
            Piece {
                step,
                role: PieceRole::Leg,
            },
            seg,
            along,
        );
    }

    /// Whether a step departing from a tip in `state` along its bound
    /// heading departs along the incoming segment's own ray: one
    /// `.tangent()` bound.
    fn along(&self, state: TipState) -> bool {
        state == TipState::DirectedIncoming && self.tangent
    }

    /// **A closing arc that lies on the first piece's circle**, where
    /// that piece is an arc and the only one drawn before it: an arc
    /// back to the entry that `.tangent()` has leave along that arc
    /// (`rounds`). The one circle through those two points with that
    /// tangent is the first piece's, and both of the loop's joints
    /// continue it. An arc whose own data fix its departure lies on that
    /// circle to within the check of it, and its joints are declared
    /// smooth as a constructed one's are. (`arc_onto(StartArriving)`
    /// departs so too, which its junction check refuses.)
    fn close_on_the_first_circle(&mut self, rounds: bool) {
        if rounds && self.first == Some(Seg::Arc) && self.filled == 2 {
            self.schedule.continue_the_one_joint();
            self.seam_continues = true;
        }
    }

    /// **A straight close declared to arrive tangent**
    /// (`Start.arrives_tangent()`), where the first piece is straight:
    /// the closing line runs through the entry along the first piece's
    /// own ray, so the seam continues it.
    fn arrive_along_the_first_line(&mut self, target: TargetKind) {
        if target == TargetKind::StartArriving && self.first == Some(Seg::Straight) {
            self.seam_continues = true;
        }
    }

    /// A fillet opened at a tip in `state`.
    fn open(&self, step: usize, run_in: Seg, state: TipState) -> Opened {
        Opened {
            step,
            run_in,
            along: self.along(state),
        }
    }

    /// Leaves `pending` to a later step.
    ///
    /// # Panics
    ///
    /// If a fill is pending already: the transition table admits no
    /// step that defers a fill while another waits, and one that did
    /// would drop the first.
    fn defer(&mut self, pending: Pending) {
        assert!(
            self.pending.is_none(),
            "the walk deferred {pending:?} at step {} over the pending {:?}",
            self.at,
            self.pending
        );
        self.pending = Some(pending);
    }

    /// Whether a corner is open.
    fn corner_open(&self) -> bool {
        matches!(self.pending, Some(Pending::Corner(_)))
    }

    fn drawn(&self) -> bool {
        self.head.is_some()
    }

    /// The open corner's run in and arc, where a corner is open;
    /// whether one was.
    fn resolve(&mut self) -> bool {
        let Some(Pending::Corner(Opened {
            step,
            run_in,
            along,
        })) = self.pending
        else {
            return false;
        };
        self.pending = None;
        self.fillet_runs(step, run_in, along);
        true
    }

    /// The open corner resolved by a binder, which leaves its arrival
    /// bound and undrawn ([`Walk::bound_arrival`]).
    fn resolve_bound(&mut self) {
        self.bound_arrival = self.resolve();
    }

    fn fillet_runs(&mut self, step: usize, run_in: Seg, along: bool) {
        self.emit(
            Piece {
                step,
                role: PieceRole::RunIn,
            },
            run_in,
            along,
        );
        self.emit(
            Piece {
                step,
                role: PieceRole::Arc,
            },
            Seg::Arc,
            false,
        );
    }

    /// The run from a fillet's arc to its arrival's end.
    fn run_out(&mut self, step: usize, seg: Seg) {
        self.emit(
            Piece {
                step,
                role: PieceRole::RunOut,
            },
            seg,
            false,
        );
    }

    /// Fills what an earlier step left to the step that lands the tip
    /// at `state`: a leg end or a close lands a fused verb's arrival and
    /// an `arc_onto`'s leg.
    fn land(&mut self, state: TipState) {
        if !matches!(state, TipState::DirectedPoint | TipState::Closed) {
            return;
        }
        match self.pending {
            Some(Pending::Arrival(Opened {
                step,
                run_in,
                along,
            })) => {
                self.pending = None;
                self.fillet_runs(step, run_in, along);
                self.run_out(step, Seg::Arc);
            }
            Some(Pending::Onto(step)) => {
                self.pending = None;
                self.leg(step, Seg::Arc, false);
            }
            Some(Pending::Corner(_)) | None => {}
        }
    }

    /// The close: the seam, the joint where the first piece starts, and
    /// where a fillet was resolved there, its retrim of that piece's
    /// start.
    fn seam(&mut self, retrims: bool) {
        let Some((first, mut window)) = self.head.clone() else {
            return;
        };
        window.extend(self.window());
        window.sort_unstable();
        window.dedup();
        self.settle(
            Settles::Joint {
                at: first,
                continues: self.seam_continues,
            },
            window.clone(),
        );
        if retrims {
            self.settle(Settles::Retrim(first), window);
        }
    }

    /// An arc leg of step `i` to `target`, from a tip in `state` that
    /// holds a bound heading: the state it lands the tip in.
    fn directed_arc(
        &mut self,
        i: usize,
        state: TipState,
        target: TargetKind,
    ) -> Result<TipState, OrderFault> {
        order::arc_leg_leaves_no_bound_arrival(self.bound_arrival)?;
        self.classified_close(target, Seg::Arc)?;
        let rounds = target != TargetKind::Point && self.along(state);
        self.leg(i, Seg::Arc, false);
        self.close_on_the_first_circle(rounds);
        Ok(reaches(target, TipState::DirectedPoint))
    }

    /// A leg closing at `target` needs a leg drawn before it: an arc
    /// spans a chord from the tip to the entry, zero with none drawn,
    /// and a straight leg classifies the seam, which reads the first
    /// leg's arm.
    fn classified_close(&self, target: TargetKind, seg: Seg) -> Result<(), OrderFault> {
        match (target, seg) {
            (TargetKind::Point, _) => Ok(()),
            (_, Seg::Arc) => {
                order::a_closing_curve_leaves_its_entry(order::Closer::Arc, self.drawn())
            }
            (_, Seg::Ellipse) => {
                order::a_closing_curve_leaves_its_entry(order::Closer::Ellipse, self.drawn())
            }
            (_, Seg::Straight) => order::seam_reads_a_first_leg(self.drawn()),
        }
    }
}

/// Where a step aimed at `target` lands: on at a point, closed at the
/// start.
fn reaches(target: TargetKind, on: TipState) -> TipState {
    match target {
        TargetKind::Point => on,
        TargetKind::Start | TargetKind::StartArriving => TipState::Closed,
    }
}

/// The state an arrival spec lands its fillet's chain in.
fn arrival_lands(spec: ArcForm) -> TipState {
    match (spec.mode(), spec.target()) {
        (ArcMode::Radius, _) => TipState::RadiusArrival,
        (ArcMode::Via, Some(TargetKind::Point)) => TipState::ViaArrival,
        (ArcMode::Via, Some(TargetKind::Start)) => TipState::ViaArrivalStart,
        (_, Some(TargetKind::Point)) => TipState::DirectedPoint,
        _ => TipState::Closed,
    }
}

/// Whether the transition table takes `step` at `state`: a row for its
/// verb, each arc spec a form that row's dispatcher admits, and a bound
/// bearing for a fillet to run ahead along.
fn admitted(state: TipState, step: StepForm) -> bool {
    let verb = step.verb();
    if !verb.states().contains(&state) {
        return false;
    }
    if matches!(step, StepForm::FilletOne(FromForm::Ahead, _)) && state.pen() != PenAt::Heading {
        return false;
    }
    let forms = arc_specs_at(verb, state);
    step.specs().iter().enumerate().all(|(i, spec)| {
        forms
            .get(i)
            .is_some_and(|f| f.admits(spec.mode(), spec.target()))
    })
}

/// How a walked chain ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// Closed, a loop.
    Closed,
    /// Open at a leg end, a path.
    Open,
}

/// **The chain `steps`, walked with values erased** (module docs), as
/// a loop.
///
/// # Errors
///
/// [`ShapeFault`] at the first step the table refuses
/// ([`ShapeFaultKind::Lattice`], also at a step after the chain closed,
/// or one past the end of a chain that does not close) or whose order
/// the replay refuses at every value ([`ShapeFaultKind::Order`]): at
/// any values that reach that step, [`super::program::replay`] refuses
/// there in the same class.
pub fn chain_shape(steps: &[StepForm]) -> Result<ChainShape, ShapeFault> {
    shape_ending(steps, End::Closed)
}

/// **The chain `steps`, walked with values erased, as a path**: one
/// that ends open at a leg end ([`TipState::DirectedPoint`]), the one
/// tip [`super::program::replay_open`] ends at.
///
/// # Errors
///
/// [`ShapeFault`] as [`chain_shape`]'s, except at the end: one past
/// the last step where the tip is anywhere but a leg end, a chain that
/// closes included (its state there [`TipState::Closed`]).
pub fn path_shape(steps: &[StepForm]) -> Result<ChainShape, ShapeFault> {
    shape_ending(steps, End::Open)
}

/// **The chain `steps`, walked with values erased as far as its steps
/// follow one another**: the shape of the steps before the one
/// [`chain_shape`] refuses, or of all of them, and that refusal, `None`
/// where the chain closes. The shape of a chain that has not closed
/// holds the pieces its steps have filled, and settles no seam.
#[must_use]
pub fn chain_so_far(steps: &[StepForm]) -> (ChainShape, Option<ShapeFault>) {
    let mut walker = Walker::new();
    for &step in steps {
        if let Err(fault) = walker.step(step) {
            // A step refused for its order may have filled a piece on
            // the way, which the replay that refuses it never draws.
            return (chain_so_far(&steps[..fault.step]).0, Some(fault));
        }
    }
    let shape = ChainShape {
        schedule: walker.schedule().clone(),
        entered: walker.entered.clone(),
        straight: walker.walk.straight.clone(),
    };
    (shape, walker.end(End::Closed).err())
}

fn shape_ending(steps: &[StepForm], end: End) -> Result<ChainShape, ShapeFault> {
    let mut entered = Vec::with_capacity(steps.len());
    let (schedule, straight) = walk_chain(steps, end, &mut entered)?;
    Ok(ChainShape {
        schedule,
        entered,
        straight,
    })
}

/// **The tip's state before each step of `steps`, as far as
/// [`chain_shape`] walks**: the step it refuses at included, so a
/// reader of the state a step meets ([`TipState::pen`]) reads it off
/// one walk.
#[must_use]
pub fn chain_states(steps: &[StepForm]) -> Vec<TipState> {
    let mut entered = Vec::with_capacity(steps.len());
    match walk_chain(steps, End::Closed, &mut entered) {
        Err(fault) if entered.len() == fault.step && fault.step < steps.len() => {
            entered.push(fault.state);
        }
        _ => {}
    }
    entered
}

fn walk_chain(
    steps: &[StepForm],
    end: End,
    entered: &mut Vec<TipState>,
) -> Result<(Schedule, Vec<bool>), ShapeFault> {
    let mut walker = Walker::new();
    let walked = steps.iter().try_for_each(|&step| walker.step(step));
    entered.clone_from(&walker.entered);
    walked?;
    walker.end(end)
}

/// **The walk, one written step at a time**: what [`chain_shape`] and
/// [`path_shape`] fold over a whole chain, and what a replay advances
/// as it records each step, so that the pieces it fills are the ones
/// this walk scheduled.
#[derive(Clone, Debug)]
pub(crate) struct Walker {
    walk: Walk,
    state: TipState,
    entered: Vec<TipState>,
}

impl Walker {
    /// A walk at the entry, no step walked.
    pub(crate) fn new() -> Self {
        Self {
            walk: Walk::new(),
            state: TipState::Entry,
            entered: Vec::new(),
        }
    }

    /// The schedule of the steps walked so far.
    pub(crate) fn schedule(&self) -> &Schedule {
        &self.walk.schedule
    }

    /// Walks the next written step.
    ///
    /// # Errors
    ///
    /// [`ShapeFault`] where the table or the step order refuses it, as
    /// [`chain_shape`]'s. A walker that refused walks no further.
    pub(crate) fn step(&mut self, step: StepForm) -> Result<(), ShapeFault> {
        let (i, state) = (self.entered.len(), self.state);
        if state == TipState::Closed || !admitted(state, step) {
            return Err(ShapeFault {
                step: i,
                state,
                kind: ShapeFaultKind::Lattice {
                    verb: Some(step.verb()),
                },
            });
        }
        self.entered.push(state);
        self.walk.schedule.open();
        self.state = walk_step(&mut self.walk, i, state, step)?;
        Ok(())
    }

    /// The schedule, and whether each of its pieces is straight, where
    /// the walk ends `end`.
    fn end(self, end: End) -> Result<(Schedule, Vec<bool>), ShapeFault> {
        let ends = match end {
            End::Closed => self.state == TipState::Closed,
            End::Open => self.state == TipState::DirectedPoint,
        };
        if !ends {
            return Err(ShapeFault {
                step: self.entered.len(),
                state: self.state,
                kind: ShapeFaultKind::Lattice { verb: None },
            });
        }
        Ok((self.walk.schedule, self.walk.straight))
    }
}

/// Walks `step`, the `i`th, from `state` into `walk`: the state it
/// lands the tip in.
fn walk_step(
    walk: &mut Walk,
    i: usize,
    state: TipState,
    step: StepForm,
) -> Result<TipState, ShapeFault> {
    use TipState as S;
    let order = |fault: OrderFault| ShapeFault {
        step: i,
        state,
        kind: ShapeFaultKind::Order(fault),
    };
    walk.at = i;
    let filled = walk.filled;
    let mut retrims = false;
    let state = match (state, step) {
        (_, StepForm::Start) | (S::Open, StepForm::At) => S::PlainPoint,
        (S::Angle, StepForm::At) => {
            walk.resolve_bound();
            S::DirectedPlain
        }
        (S::RadiusArrival, StepForm::At) => S::RadiusArrivalAt,
        (S::RadiusArrivalDir, StepForm::At) => S::DirectedPoint,
        (_, StepForm::At) => unreachable!("`at` has a row at {state:?}: admitted above"),
        (s, StepForm::Angle | StepForm::Toward) => match s {
            S::Open => S::Angle,
            S::PlainPoint => {
                walk.resolve_bound();
                S::DirectedPlain
            }
            S::DirectedPoint => {
                walk.tangent = false;
                S::DirectedIncoming
            }
            S::RadiusArrival => S::RadiusArrivalDir,
            S::ViaArrivalStart => S::Closed,
            S::ArcOntoStart => {
                order::a_closing_curve_leaves_its_entry(order::Closer::Arc, walk.onto_start_drawn)
                    .map_err(order)?;
                S::Closed
            }
            _ => S::DirectedPoint,
        },
        (_, StepForm::Tangent | StepForm::Cusp | StepForm::Turn) => {
            walk.tangent = step == StepForm::Tangent;
            S::DirectedIncoming
        }
        (_, StepForm::Line | StepForm::LineToCoordinate(_)) => {
            let along = walk.along(state);
            walk.leg(i, Seg::Straight, along);
            S::DirectedPoint
        }
        (_, StepForm::LineTo(target)) => {
            let along = walk.along(state);
            walk.resolve();
            walk.classified_close(target, Seg::Straight)
                .map_err(order)?;
            walk.leg(i, Seg::Straight, along);
            walk.arrive_along_the_first_line(target);
            reaches(target, S::DirectedPoint)
        }
        (S::DirectedPlain | S::DirectedIncoming, StepForm::ArcTo(spec)) => walk
            .directed_arc(i, state, spec.target().unwrap_or(TargetKind::Point))
            .map_err(order)?,
        (_, StepForm::ArcTo(spec)) => {
            let target = spec.target().unwrap_or(TargetKind::Point);
            let site = match target {
                TargetKind::Point => order::site::ARC_TO,
                TargetKind::Start | TargetKind::StartArriving => order::site::ARC_TO_START,
            };
            order::arc_leg_leaves_no_open_fillet(walk.corner_open(), site).map_err(order)?;
            walk.classified_close(target, Seg::Arc).map_err(order)?;
            walk.leg(i, Seg::Arc, false);
            reaches(target, S::DirectedPoint)
        }
        (_, StepForm::EllipseTo(_, target)) => {
            order::arc_leg_leaves_no_open_fillet(walk.corner_open(), order::site::ELLIPSE_TO)
                .map_err(order)?;
            order::arc_leg_leaves_no_bound_arrival(walk.bound_arrival).map_err(order)?;
            walk.classified_close(target, Seg::Ellipse).map_err(order)?;
            walk.leg(i, Seg::Ellipse, false);
            reaches(target, S::DirectedPoint)
        }
        (_, StepForm::ArcOnto(target)) => {
            order::arc_leg_leaves_no_open_fillet(walk.corner_open(), order::site::ARC_ONTO)
                .map_err(order)?;
            let drawn = walk.drawn();
            walk.onto_start_drawn = drawn;
            walk.defer(Pending::Onto(i));
            match target {
                TargetKind::Point => S::ArcOnto,
                TargetKind::Start => S::ArcOntoStart,
                TargetKind::StartArriving => {
                    order::a_closing_curve_leaves_its_entry(order::Closer::Arc, drawn)
                        .map_err(order)?;
                    S::Closed
                }
            }
        }
        (_, StepForm::Fillet) => {
            walk.defer(Pending::Corner(walk.open(i, Seg::Straight, state)));
            S::Open
        }
        (_, StepForm::ArcFillet(_)) => {
            fused_leaves_no_open_fillet(walk, state).map_err(order)?;
            order::arc_leg_leaves_no_bound_arrival(walk.bound_arrival).map_err(order)?;
            walk.defer(Pending::Corner(walk.open(i, Seg::Arc, state)));
            S::Open
        }
        (_, StepForm::FilletArc(spec)) => {
            walk.defer(Pending::Arrival(walk.open(i, Seg::Straight, state)));
            arrival_lands(spec)
        }
        (_, StepForm::ArcFilletArc(_, spec2)) => {
            fused_leaves_no_open_fillet(walk, state).map_err(order)?;
            order::arc_leg_leaves_no_bound_arrival(walk.bound_arrival).map_err(order)?;
            walk.defer(Pending::Arrival(walk.open(i, Seg::Arc, state)));
            arrival_lands(spec2)
        }
        (_, StepForm::FilletOne(from, to)) => {
            fused_leaves_no_open_fillet(walk, state).map_err(order)?;
            order::arc_leg_leaves_no_bound_arrival(walk.bound_arrival).map_err(order)?;
            if to.reads_the_start() {
                order::seam_reads_a_first_leg(walk.drawn()).map_err(order)?;
            }
            let run_in = match from {
                FromForm::Ahead => Seg::Straight,
                FromForm::Arc(_) => Seg::Arc,
            };
            let along = walk.along(state);
            walk.fillet_runs(i, run_in, along);
            if let Some(run_out) = to.run_out() {
                walk.run_out(i, run_out);
            }
            if let ToForm::EndsAt(target) = to {
                walk.arrive_along_the_first_line(target);
            }
            reaches(to.target(), S::DirectedPoint)
        }
        (_, StepForm::FarEndTo) => {
            walk.resolve();
            walk.leg(i, Seg::Straight, false);
            S::DirectedPoint
        }
        (_, StepForm::CloseTo) => {
            order::seam_fillet_retrims_a_straight_side(walk.first == Some(Seg::Straight))
                .map_err(order)?;
            retrims = walk.resolve();
            S::Closed
        }
        (_, StepForm::CircleSplit { n }) => {
            order::circle_split_count(n).map_err(order)?;
            carrier(walk, i, carrier_pieces(Verb::CircleSplit, n), Seg::Arc)
        }
        (_, StepForm::Circle) => carrier(walk, i, carrier_pieces(Verb::Circle, 0), Seg::Arc),
        (_, StepForm::Ellipse) => carrier(walk, i, carrier_pieces(Verb::Ellipse, 0), Seg::Ellipse),
        (_, StepForm::Rectangle) => {
            carrier(walk, i, carrier_pieces(Verb::Rectangle, 0), Seg::Straight)
        }
    };
    walk.land(state);
    if state == S::Closed {
        walk.seam(retrims);
    }
    walk.done(walk.filled > filled);
    Ok(state)
}

/// A fused verb's incoming arc from a plain point, which is an open
/// fillet's arrival anchor where one is open.
fn fused_leaves_no_open_fillet(walk: &Walk, state: TipState) -> Result<(), OrderFault> {
    if state != TipState::PlainPoint {
        return Ok(());
    }
    order::arc_leg_leaves_no_open_fillet(walk.corner_open(), order::site::ARC_FILLET)
}

/// A complete-loop form's `pieces`, each a `seg`, drawn whole: the chain
/// is closed. Where they are curved the form is one carrier cut at
/// stations (a `circle`'s, a `circle_split`'s), so each joint of two
/// pieces or more continues it; an `ellipse` is one piece, and has none.
fn carrier(walk: &mut Walk, step: usize, pieces: u32, seg: Seg) -> TipState {
    let continues = seg != Seg::Straight && pieces >= 2;
    for k in 0..pieces {
        walk.fill(
            Piece {
                step,
                role: PieceRole::Piece(k),
            },
            seg,
            continues,
        );
    }
    walk.seam_continues = continues;
    TipState::Closed
}
