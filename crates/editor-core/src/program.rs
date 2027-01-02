//! **The profile-program payload (LIB-SWITCH §4, PROFILES-V2 §§V1–V4):
//! the program IS the profile's definition.**
//!
//! [`ProfileProgram`] replaces the retired opaque `ProfileDesc` as
//! `Node::Profile`'s payload: a list of [`LoopEntry`], each a drawn
//! [`LoopProgram`] or a block of one, in 2-D coordinates of its own. A
//! loop-program is the constructor-call sequence as data — the chain vocabulary's steps with every CONTINUOUS argument an [`Expr`](crate::expr::Expr)
//! (V2's dimension table) and every STRUCTURAL argument a literal tag
//! (verb identity, winding, `Start`, the `circle_split` count).
//!
//! # The strict door (V1, wire.rs's rule at the program layer)
//!
//! Nothing here can mint a `profile::ProfileLoop`. Evaluation RESOLVES
//! the expressions at `f64` and hands
//! the resolved steps to `profile::replay` — the driver, hence the
//! typed binders and every check they carry. Deserialization rebuilds
//! THIS type (through `Expr`'s dimension doors); the only path from
//! steps to geometry runs through the driver.
//!
//! # f64 resolution (V2, the verified asymmetry)
//!
//! Program expressions resolve at **f64**, never at the evaluation
//! scalar: profile geometry feeds C6 structure selection (junction
//! classes, fillet fits), which must be decided once, identically for
//! every lane — exactly the stored-f64-bits behavior the retired
//! representation had. Node MAGNITUDE slots stay lane-live; the
//! asymmetry is inherited from `Doc::var_env`, not invented here.
//!
//! # Caches (V3)
//!
//! Replayed segments are the node's evaluated payload in the existing
//! per-node memo (`eval/mod.rs`'s prior-Evaluation reuse); NOTHING new
//! is persisted — the derived-value list in `persist`'s module docs
//! gains the segments. D9 makes the load-time rebuild exact.

use geom_core::{Decide, Point2};
use profile::{ArcSweep, Step, Target};
use serde::{Deserialize, Serialize};

use crate::eval::{CanonicalSegment, LoopAnchor};
use crate::expr::{Dimension, DimensionError, EvalError, UnitSym, VarEnv, eval_var};
use crate::formula::Formula;
use crate::node::{PointArg, SlotId, StepArg, StepId, find_row};
use crate::say;
use crate::var::VarId;
use geom_core::Tol;

/// **One declaration, two projections** — a document vocabulary's enum,
/// and the variant names it declares.
///
/// `profile` declares each of its three vocabularies once and projects
/// `Verb::ALL`, `ArcMode::ALL` and `TargetKind::ALL` from the same
/// declaration, so a census keyed on one grows with the vocabulary
/// rather than behind it. The three enums below are those vocabularies'
/// SECOND spelling — G1 layering keeps expressions and serde out of the
/// kernel crate — and they had no such projection.
///
/// What that cost is one direction of the construct hop. A variant
/// added to a document enum is forced through every match that consumes
/// it, so it cannot ship un-noticed; but every one of those arms may
/// legally resolve it into an EXISTING kernel form, and when one does
/// the kernel-anchored censuses stay green (`Verb::ALL`, `ArcMode::ALL`
/// and `TargetKind::ALL` are all still fully witnessed) while the
/// document form silently authors something nobody wrote.
///
/// `ALL_NAMES` is the anchor for that direction. It is derived from the
/// declaration at COMPILE time, so there is nothing to keep in step and
/// **nothing in FRONT of a variant's name can hide it** — a doc comment,
/// an attribute, a `cfg`, a `cfg_attr`, any stack of them: the macro
/// captures them as metas and projects the name behind them.
/// `tests/switch_program_vocabulary.rs` is keyed on it, and a variant
/// that reaches no witness there reds.
///
/// Two places where the projection and the witness side disagree, both
/// in the LOUD direction, because a census that is wrong quietly is the
/// thing this replaced:
///
/// - a `#[cfg]` that gates a variant OUT removes it from the enum and
///   leaves it in `ALL_NAMES` — the metas ride the variant, not the
///   name list. So the projection is a SUPERSET under `cfg`: it
///   over-demands a witness for a variant that is not there and reds.
///   It cannot hide one.
/// - a RAW IDENTIFIER projects as `stringify!` writes it (`r#type`)
///   while the witness side reads a `Debug` rendering (`type`), so a
///   correctly declared and correctly witnessed raw-ident variant would
///   red spuriously. No variant here is one; if one arrives, the fix is
///   to strip the `r#` on one side, and this note is the reason the red
///   will make sense.
macro_rules! document_vocabulary {
    (
        $(
            $(#[$enum_meta:meta])*
            $vis:vis enum $name:ident
                $(<$slot:ident $(: $slot_bound:path)? = $slot_default:ty>)? {
                $(
                    $(#[$variant_meta:meta])*
                    $variant:ident $(( $($tuple:tt)* ))? $({ $($named:tt)* })?
                ),* $(,)?
            }
        )*
    ) => {
        $(
            $(#[$enum_meta])*
            $vis enum $name $(<$slot $(: $slot_bound)? = $slot_default>)? {
                $(
                    $(#[$variant_meta])*
                    $variant $(( $($tuple)* ))? $({ $($named)* })?
                ),*
            }

            impl $name {
                /// Every variant this vocabulary declares, in
                /// declaration order — projected from the same
                /// declaration as the variants, so a census keyed on it
                /// grows with the vocabulary rather than behind it.
                #[doc(hidden)]
                pub const ALL_NAMES: &'static [&'static str] = &[$(stringify!($variant)),*];
            }
        )*

        /// **Every document vocabulary, projected rather than typed.**
        ///
        /// `ALL_NAMES` closes *a variant arrives without a witness*.
        /// This closes the same failure one level up — *a VOCABULARY
        /// arrives without a census* — and it has to be closed the same
        /// way, because a roster typed out on the test side is a second
        /// list kept in step with this one by hand, which is the defect
        /// the whole macro exists to remove.
        ///
        /// It is projected from the single invocation below, and that
        /// invocation is single by construction **within this module**:
        /// the constant is emitted once per invocation, so a second
        /// invocation in the same module is an `E0428` duplicate. The
        /// qualifier is load-bearing — `E0428` is scoped to one module's
        /// value namespace, so a second invocation inside a CHILD module
        /// compiles clean and projects a second roster that the census
        /// never reads. `program.rs` has no child modules, so the list
        /// is complete today; what makes it complete is that fact and
        /// not the macro.
        ///
        /// **What it does not cover, stated, with the live instance
        /// named:** an enum declared with a plain `pub enum` rather than
        /// through this macro has no `ALL_NAMES`, is absent from this
        /// list, and nothing detects that it should have been in either.
        /// This file holds two such enums today — [`ProgramRefusal`] and
        /// [`RecordedProgramError`] — and they are deliberately out:
        /// they are the REFUSAL and ERROR vocabularies, produced by this
        /// crate for a caller to read, with no construct hop that builds
        /// a kernel form out of them and so no laundering direction to
        /// guard. [`LoopProgram`] was the third, and it is IN: its
        /// `resolve` is a construct hop like the other three. The test
        /// for membership is that construct hop, not the naming.
        /// Closing the general case needs a walk over the file's
        /// declarations, which is a text scan, which is what this macro
        /// replaced and for a reason, so the limit is stated here and
        /// not closed.
        ///
        /// **Cost, stated:** rustfmt does not format the body of a macro
        /// invocation, so every declaration below is outside its reach
        /// and no gate will report drift there. The trade was taken
        /// deliberately — the macro closes a SILENT failure class and
        /// formatting drift is visible to any reader — but it is a real
        /// cost and it is not detected. A gate for it was weighed and declined
        /// (`work/ciw/rustfmt-does-not-reach-a-macro-wrapped-declaration-block.md`, closed).
        #[doc(hidden)]
        pub const DOCUMENT_VOCABULARIES: &[(&str, &[&str])] =
            &[$((stringify!($name), <$name>::ALL_NAMES)),*];
    };
}

document_vocabulary! {
/// Where a target-taking step ends: an authored point (two Length
/// expressions) or the entry vertex (`Start` — structural; targeting it
/// closes the loop). Mirrors `profile::Target`.
///
/// `res_target` matches THIS vocabulary and constructs
/// [`profile::Target`], so a form added here alone can be resolved into
/// an existing kernel form and never be seen. [`Self::ALL_NAMES`] is
/// what forces it to reach a witness instead.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum ProgramTarget<S: crate::expr::Slot = crate::VarId> {
    /// An authored absolute point in the profile frame.
    Point(S::Read),
    /// The entry vertex: this step closes the loop.
    Start,
    /// The entry vertex with the seam's TANGENT JOINT declared — a
    /// structural tag, no expressions (so it contributes no slots) and
    /// no payload: there is exactly one declaration to make there.
    StartArriving,
    /// **A crossing of a face's trace** (D10, "Constructing a
    /// coincidence"): the piece runs on until it crosses the trace of
    /// face `face` of the frame the profile is drawn on
    /// ([`DrawnOn::faces`], by place) at `crossing`. A line runs along
    /// its heading; an arc about its centre.
    OnTrace {
        /// The face, by its place in [`DrawnOn::faces`] (structural).
        face: u32,
        /// Which crossing (structural).
        crossing: TraceCrossing,
    },
    /// The point along the heading whose sketch `x` is as written, ahead
    /// of the pen and inside the session box: a line runs on until it
    /// reaches it ([`profile::Step::LineToCoordinate`]). Its end has that
    /// `x`, to the bit. Only a line takes one.
    AtX(S),
    /// The same for the sketch's `y`.
    AtY(S),
}

/// A direction as a step writes it, mirroring [`profile::Direction`]: an
/// angle, or the exact components of a ray.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum ProgramDirection<S: crate::expr::Slot = crate::VarId> {
    /// The direction at an angle from the profile's +x.
    Angle(S),
    /// A ray's components (Scalar — ratio only).
    Toward {
        /// x component.
        dx: S,
        /// y component.
        dy: S,
    },
}

/// Where `arc_onto` ends and the direction it arrives along. Mirrors
/// [`profile::DirectedTarget`]. A target found from the pen
/// ([`ProgramTarget::OnTrace`] and its like) is no form here: it is read
/// along a heading that the arc does not have.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum ProgramDirectedTarget<S: crate::expr::Slot = crate::VarId> {
    /// An authored point, arrived at along `dir`.
    Point {
        /// The point.
        p: S::Read,
        /// The direction the arc arrives along.
        dir: ProgramDirection<S>,
    },
    /// The entry vertex, arrived at along `dir`: this step closes the
    /// loop.
    Start {
        /// The direction the arc arrives along.
        dir: ProgramDirection<S>,
    },
    /// The entry vertex, arrived at along its own direction, the seam's
    /// tangent joint declared.
    StartArriving,
}

/// One Expr-bearing recorded verb — the document-layer mirror of
/// [`profile::Step`], structural tags literal, continuous args [`Expr`](crate::expr::Expr)
/// (V2's table: coordinates/lengths/radii `Length`, angle/turn/phase
/// `Angle`, bulge and director components `Scalar`).
///
/// It is a second spelling of a vocabulary `profile` declares once,
/// and it has to be: a step here carries `Expr`s and serializes, and
/// G1 layering keeps both out of the kernel crate. It is the SECOND
/// and last: this type is also the persisted form, so a verb added
/// here is a FORMAT change and the persisted spelling of every verb
/// is pinned as literals in `tests/switch_program_vocabulary.rs` —
/// the one thing on this wire that renaming a variant does not move
/// with itself.
/// [`LoopProgram::from_recorded`] below
/// is exhaustive on [`profile::Step`], so a verb the transition table
/// gains breaks this file at compile, and
/// `tests/switch_program_vocabulary.rs` is the census that makes it
/// break for the right reason: the verb has to arrive HERE, not merely
/// be discharged in `from_recorded`'s error arm.
///
/// Which step may follow which is the transition table's
/// ([`profile::Verb::states`]), and a step out of place is refused
/// naming the steps its tip state takes ([`ProgramRefusal::Transition`]).
///
/// Fields are public data (the node-slot pattern: dimensions are
/// checked at the edit door via `ProfilePayload::rows` +
/// [`StepArg::dimension`], and at the persistence doors' shared
/// validator — never trusted from a parsed file).
///
/// The mirror direction is [`Self::ALL_NAMES`]'s: `res_step` matches
/// THIS vocabulary and constructs [`profile::Step`], so a verb added
/// here alone can be resolved into an existing kernel verb, leaving
/// `Verb::ALL` fully witnessed and the document verb unexercised.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum ProgramStep<S: crate::expr::Slot = crate::VarId> {
    /// `start(p)`: the chain's first step.
    Start(S::Read),
    /// `.at(p)`: a fillet's arrival anchor.
    At(S::Read),
    /// `.angle(θ)` (radians).
    Angle(S),
    /// **G1** `.toward(dx, dy)` — exact components, ratio-only.
    Toward {
        /// x component (Scalar).
        dx: S,
        /// y component (Scalar).
        dy: S,
    },
    /// `.tangent()` — structural, no arguments.
    Tangent,
    /// `.cusp()` — structural, no arguments: the declared
    /// reverse-tangent junction (D1's wedge-0/2π authoring door).
    Cusp,
    /// `.turn(δ)`.
    Turn(S),
    /// `line(len)`.
    Line(S),
    /// `line_to(target)`.
    LineTo(ProgramTarget<S>),
    /// `arc_to(spec)` — the sharp arc leg, every §2c mode in the one
    /// unified spec record (derived quantities re-derived at replay).
    ArcTo(ProgramArcData<S>),
    /// `ellipse_to(Stretched { c, along, factor, winding, p })` — the arc
    /// of the ellipse that the circle about `c` through the tip becomes
    /// when it is stretched by `factor` along `along`.
    EllipseTo {
        /// The ellipse's centre.
        c: S::Read,
        /// The stretch direction's components (Scalar — ratio only).
        along: [S; 2],
        /// The size along `along` over the size across it (Scalar).
        factor: S,
        /// Travel sense (structural).
        #[serde(with = "crate::persist::wire::arc_sweep")]
        winding: ArcSweep,
        /// The authored endpoint (`Start` closes).
        target: ProgramTarget<S>,
    },
    /// `arc_onto(target)` — the arc whose END tangent its target names.
    ArcOnto(ProgramDirectedTarget<S>),
    /// `.fillet(r)` — the tangent arc at the corner between the
    /// incoming line and the arrival line. The corner is never
    /// authored: the incoming leg ends at a point on its line short of
    /// the corner, and the arrival side's binders fix the other line.
    /// The steps around it are [`profile::Step::Fillet`]'s rows.
    Fillet(S),
    /// **§2c** `fillet_arc(r, spec)` — line incoming, arc arrival; the
    /// corner is never authored, as for [`Self::Fillet`]
    /// ([`profile::Step::FilletArc`]).
    FilletArc {
        /// The fillet radius.
        radius: S,
        /// The arc-arrival spec.
        spec: ProgramArcData<S>,
    },
    /// **§2c** `arc_fillet(spec, r)` — fused arc incoming, line arrival
    /// ([`profile::Step::ArcFillet`]).
    ArcFillet {
        /// The fused incoming-arc spec.
        spec: ProgramArcData<S>,
        /// The fillet radius.
        radius: S,
    },
    /// **§2c** `arc_fillet_arc(spec, r, spec₂)` — fused arc incoming,
    /// arc arrival ([`profile::Step::ArcFilletArc`]).
    ArcFilletArc {
        /// The fused incoming-arc spec.
        spec: ProgramArcData<S>,
        /// The fillet radius.
        radius: S,
        /// The arc-arrival spec.
        spec2: ProgramArcData<S>,
    },
    /// **G1** `.to(anchor)` — the far-end anchor: ends a fillet's
    /// arrival side at `anchor`.
    FarEndTo(S::Read),
    /// `.to(Start)` — the seam-fillet close (structural): the open
    /// arrival side is the chain's first leg.
    CloseTo,
    /// **The heading along a face's trace** (D10, "Constructing a
    /// coincidence"): a director setting the departure to the tangent
    /// of the trace the previous piece ran onto
    /// ([`ProgramTarget::OnTrace`]), at the crossing it reached, with
    /// or against it (structural).
    AlongTrace {
        /// With or against the trace.
        sense: TraceSense,
    },
}

/// The document-layer mirror of [`profile::ArcData`] (§2c's unified
/// arc-spec record): continuous fields [`Expr`](crate::expr::Expr), structural tags
/// literal (`side`, `winding`, `Start`).
///
/// It is the arc-mode vocabulary's second spelling, and it has to be
/// for the reason [`ProgramStep`] does. A mode the kernel vocabulary
/// gains does break this crate at compile — `spec_lit` and the two
/// content-key hashers are exhaustive on `profile::ArcData` — but
/// each of those breaks can be discharged where it stands, with a
/// refusal arm and a tag, while this enum — which is the wire — and
/// the expression-slot roles stay short: the hop that would need them,
/// `res_spec`, matches THIS type and CONSTRUCTS the kernel one, so it
/// keeps compiling. What forces arrival is the mode census in
/// `tests/switch_program_vocabulary.rs`, keyed on
/// [`profile::ArcMode::ALL`]: its witness is a match on the mode tag,
/// so a mode with no document spelling is a compile error there.
///
/// That census is keyed on the KERNEL vocabulary and says nothing about
/// a mode added HERE alone — `res_spec` would resolve it into an
/// existing kernel mode and every clause keyed on `ArcMode::ALL` would
/// stay green. [`Self::ALL_NAMES`] is that direction's anchor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum ProgramArcData<S: crate::expr::Slot = crate::VarId> {
    /// `Radius { r, side }` — arrival mode, centre derived.
    Radius {
        /// The carrier radius.
        r: S,
        /// Which side of the tangent the centre sits on (structural).
        #[serde(with = "crate::persist::wire::arc_side")]
        side: profile::ArcSide,
    },
    /// `Bulge { p, b }` — the bulge is AUTHORED data.
    Bulge {
        /// The authored endpoint.
        target: ProgramTarget<S>,
        /// The authored bulge (M2 convention, Scalar).
        b: S,
    },
    /// `Via { q, p }` — bulge derived at replay.
    Via {
        /// A point the arc passes through.
        q: S::Read,
        /// The authored endpoint.
        target: ProgramTarget<S>,
    },
    /// `Center { c, winding, p }` — bulge derived at replay.
    Center {
        /// The carrier centre.
        c: S::Read,
        /// Travel sense (structural).
        #[serde(with = "crate::persist::wire::arc_sweep")]
        winding: ArcSweep,
        /// The authored anchor/endpoint (`Start` closes).
        target: ProgramTarget<S>,
    },
    /// `Sweep { r, side, angle }` — endpoint derived at replay.
    Sweep {
        /// The carrier radius.
        r: S,
        /// Which side the centre sits on (structural).
        #[serde(with = "crate::persist::wire::arc_side")]
        side: profile::ArcSide,
        /// The swept central angle.
        angle: S,
    },
    /// `ArcLen { r, side, len }` — endpoint derived at replay.
    ArcLen {
        /// The carrier radius.
        r: S,
        /// Which side the centre sits on (structural).
        #[serde(with = "crate::persist::wire::arc_side")]
        side: profile::ArcSide,
        /// The arc length.
        len: S,
    },
    /// `End { p }` — the arc along the bound heading, its shape derived
    /// at replay.
    End {
        /// The authored endpoint (`Start` closes).
        target: ProgramTarget<S>,
    },
}

/// One loop's program: a CHAIN step list, or one of the complete-loop
/// forms (`circle` / `circle_split` / `ellipse` / `rectangle` — one-step programs
/// whose form is structural). The chain-vs-complete-loop distinction is
/// the enum, so "a circle program is exactly one step" is
/// unrepresentable to violate.
///
/// **It is a document vocabulary, and [`Self::resolve`] is its construct
/// hop**, the fourth one: it matches THIS enum and builds
/// `Step::Circle` / `Step::CircleSplit` / `Step::Ellipse` / `Step::Rectangle`, so a form added here
/// alone can be resolved into an existing kernel step and never be
/// seen. That is [`ProgramStep`]'s hazard one level out, and
/// [`Self::ALL_NAMES`] is its anchor for the same reason.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum LoopProgram<S: crate::expr::Slot = crate::VarId> {
    /// A chain-vocabulary step list (must end in a `Start`-targeting
    /// verb — checked by replay, not representation).
    Chain(Vec<ProgramStep<S>>),
    /// `circle(centre, r)` — the seamless closed carrier.
    Circle {
        /// The circle's centre.
        centre: S::Read,
        /// The circle's radius.
        radius: S,
    },
    /// `circle_split(centre, r, n, phase)` — the declared-subdivision
    /// closed carrier (corpus ruling (a); `n` STRUCTURAL).
    CircleSplit {
        /// The carrier's centre.
        centre: S::Read,
        /// The carrier's radius.
        radius: S,
        /// The subdivision count (structural, ≥ 2 at replay).
        n: u32,
        /// The first vertex's angle from +x.
        phase: S,
    },
    /// `ellipse(centre, along, a, b)` — the whole ellipse as written
    /// (PATHS-DESIGN §2a).
    Ellipse {
        /// The ellipse's centre.
        centre: S::Read,
        /// The direction `a` lies along (ratio only, but one whose length
        /// is within the tolerance of zero refuses).
        along: [S; 2],
        /// The semi-axis along `along`.
        a: S,
        /// The semi-axis across it.
        b: S,
    },
    /// `rectangle(centre, width, height)` — the axis-aligned rectangle
    /// as written (PATHS-DESIGN §1a).
    Rectangle {
        /// The rectangle's centre.
        centre: S::Read,
        /// Its extent along x.
        width: S,
        /// Its extent along y.
        height: S,
    },
}

/// **A loop of the face a profile is drawn on** ([`LoopEntry::OfFace`]):
/// a loop its author reads and does not draw, as the face has it at each
/// evaluation (`names/README.md`, N1 "a face's own loop"). It holds no
/// number and no face: the face is the chart's the profile is drawn on
/// ([`DrawnOn::frame`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum FaceLoop<R = crate::VarId> {
    /// The face's outline.
    Outline,
    /// The hole of the face that `edge` picks out (N5): the one that what
    /// is left of the edge lies in.
    Hole {
        /// An `Edge` read of an edge of the hole.
        edge: R,
    },
}

/// **An entry of a profile's list of loops** ([`ProfileProgram::loops`]):
/// a loop of the vocabulary drawn once, a block of one, or a loop of the
/// face the profile is drawn on. A [`LoopProgram`] converts into the entry
/// that draws it once. Asked about its steps, a block answers as its body,
/// and a face's loop, which is read and not drawn, as one that writes none
/// of the vocabulary's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub enum LoopEntry<S: crate::expr::Slot = crate::VarId> {
    /// A loop drawn once.
    Drawn(LoopProgram<S>),
    /// `each k { loop }` (`docs/PATHS-DESIGN.md` §2 *Composition*):
    /// `body` drawn once per value of `index`, with `index` bound to
    /// the value. One written loop: its steps and step ids are its
    /// body's, its rows its body's and the index's own
    /// ([`StepArg::Index`], at step 0), and it takes `index` whole
    /// (DESIGN `[repetition]`), so the profile holding it is one
    /// profile and not a family.
    Each {
        /// The index it repeats over: a slot like any other, which
        /// lowers to the index variable it names (a formula that is no
        /// lone index is refused, [`ProgramRefusal::NotAnIndex`]).
        index: S,
        /// The loop drawn at each value.
        body: LoopProgram<S>,
    },
    /// **A loop of the face the profile is drawn on** ([`FaceLoop`]). One
    /// written step, whatever sides the face has: they are the body's to
    /// say, so without an evaluation it draws nothing that a reader can
    /// list ([`ProfilePartition::denotes`]).
    OfFace(FaceLoop<S::Read>),
}
}

impl<S: crate::expr::Slot> From<LoopProgram<S>> for LoopEntry<S> {
    fn from(drawn: LoopProgram<S>) -> Self {
        Self::Drawn(drawn)
    }
}

impl<S: crate::expr::Slot> From<FaceLoop<S::Read>> for LoopEntry<S> {
    fn from(of: FaceLoop<S::Read>) -> Self {
        Self::OfFace(of)
    }
}

impl<R> FaceLoop<R> {
    /// The hole's edge read; none for the outline.
    pub fn read(&self) -> Option<&R> {
        match self {
            Self::Outline => None,
            Self::Hole { edge } => Some(edge),
        }
    }

    /// [`Self::read`], exclusive.
    fn read_mut(&mut self) -> Option<&mut R> {
        match self {
            Self::Outline => None,
            Self::Hole { edge } => Some(edge),
        }
    }

    /// Which of the face's loops it is.
    #[must_use]
    pub fn kind(&self) -> crate::face_loop::FaceLoopKind {
        match self {
            Self::Outline => crate::face_loop::FaceLoopKind::Outline,
            Self::Hole { .. } => crate::face_loop::FaceLoopKind::Hole,
        }
    }

    /// **This loop in another slot form**, its read through `read`.
    ///
    /// # Errors
    ///
    /// `read`'s.
    pub fn try_map<R2, E>(
        &self,
        read: impl FnOnce(&R) -> Result<R2, E>,
    ) -> Result<FaceLoop<R2>, E> {
        Ok(match self {
            Self::Outline => FaceLoop::Outline,
            Self::Hole { edge } => FaceLoop::Hole { edge: read(edge)? },
        })
    }
}

/// The seat of written loop `loop_`'s hole edge
/// ([`crate::OperandSlot::HoleEdge`]).
fn hole_seat(loop_: usize) -> crate::OperandSlot {
    crate::OperandSlot::HoleEdge(loop_)
}

/// **Which crossing of a trace a piece runs to**: the `nth` (from 1)
/// place along the piece where it enters, or leaves, the face's
/// material — read off the face's outward normal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TraceCrossing {
    /// Into the material, or out of it.
    pub passage: TracePassage,
    /// Which such crossing, from 1.
    pub nth: u32,
}

impl TraceCrossing {
    /// The first crossing in `passage`.
    #[must_use]
    pub fn first(passage: TracePassage) -> Self {
        Self { passage, nth: 1 }
    }
}

/// Which way a piece passes a face's carrier at a crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TracePassage {
    /// Into the face's material: against its outward normal.
    Enter,
    /// Out of the face's material: along its outward normal.
    Leave,
}

impl TracePassage {
    /// The word a reader says.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Enter => "enters",
            Self::Leave => "leaves",
        }
    }
}

/// **Which way along a trace** [`ProgramStep::AlongTrace`] heads.
/// `With` runs with the face's material on the left in the sketch:
/// the in-plane outward normal turned a quarter turn the sketch's way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TraceSense {
    /// Material on the left.
    With,
    /// Material on the right.
    Against,
}

/// **The frame a profile is drawn on, and the faces it traces** (D10
/// `[variables.kinds]`, "Constructing a coincidence"). The profile is in
/// the frame's space, its plane the frame's `xy`, and so is every sweep
/// of it ([placement.spaces]); each face is a face of that space whose
/// trace a step reads by place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DrawnOn<R = VarId> {
    /// The frame: a `Frame` pose read.
    pub frame: R,
    /// The traced faces: `Face` selection reads.
    pub faces: Vec<R>,
}

/// The profile node's payload: its loops, in any order.
///
/// Which loops bound material and which bound holes is read off how the
/// loops nest (`profile::ValidatedProfile::regions`), never off where
/// one stands in this list.
///
/// # A profile is 2-D
///
/// A free profile reads no plane: its numbers are read only against
/// each other, in coordinates of its own (D10, `[placement]`). A
/// construction that reads it is built in its own coordinates, the
/// profile's plane its `xy`, and a placement says where it stands.
/// A profile drawn on a frame ([`ProfileProgram::on`]) is in the
/// frame's space, its plane the frame's `xy`, and reads there the
/// traces of faces of that space; every sweep of it is in that space.
/// One drawn on a face's chart may hold loops of that face as loops of its
/// own ([`FaceLoop`]).
///
/// # Equality is BIT equality
///
/// `PartialEq` compares expressions by `Expr::bit_eq` — the canonical
/// payload's equality IS the D7 replay-identity comparator. Display
/// units are invisible to it (they are invisible to `bit_eq` itself,
/// D7).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound = "")]
pub struct ProfileProgram<S: crate::expr::Slot = crate::VarId> {
    /// The loops, each drawn once, a block, or a loop of the face it is
    /// drawn on.
    pub loops: Vec<LoopEntry<S>>,
    /// **Every authored step's minted id**, per loop and per step in
    /// program order ([`LoopEntry::authored_steps`] of them per loop):
    /// what a profile piece's name spells (`names/README.md`, "N1, the
    /// profile pieces").
    ///
    /// The document's edit doors mint them from its mint chain
    /// ([`crate::mint::Mint`]) — `InsertNode` every one, `SetProgram` each step it does
    /// not keep — so a program on its way IN carries none (`InsertNode`
    /// refuses one that does), and a program at rest carries exactly
    /// one per step, unique across the document, which the load door
    /// checks.
    pub ids: Vec<Vec<StepId>>,
    /// **The frame the profile is drawn on**, where it is drawn on one
    /// ([`DrawnOn`]); a free profile reads nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<DrawnOn<S::Read>>,
}

impl<R> DrawnOn<R> {
    /// The reads, each at its seat: the frame, then each traced face.
    fn rows(&self) -> Vec<(crate::OperandSlot, &R)> {
        let mut out = vec![(crate::OperandSlot::Frame, &self.frame)];
        out.extend(
            self.faces
                .iter()
                .enumerate()
                .map(|(i, face)| (crate::OperandSlot::Traced(i), face)),
        );
        out
    }

    /// [`Self::rows`], exclusive.
    fn rows_mut(&mut self) -> Vec<(crate::OperandSlot, &mut R)> {
        let mut out = vec![(crate::OperandSlot::Frame, &mut self.frame)];
        out.extend(
            self.faces
                .iter_mut()
                .enumerate()
                .map(|(i, face)| (crate::OperandSlot::Traced(i), face)),
        );
        out
    }

    /// **The reads in another form**, each through `read`, handed its
    /// seat.
    ///
    /// # Errors
    ///
    /// The first refusal of `read`.
    pub fn try_map<R2, E>(
        &self,
        read: &mut dyn FnMut(crate::OperandSlot, &R) -> Result<R2, E>,
    ) -> Result<DrawnOn<R2>, E> {
        Ok(DrawnOn {
            frame: read(crate::OperandSlot::Frame, &self.frame)?,
            faces: self
                .faces
                .iter()
                .enumerate()
                .map(|(i, face)| read(crate::OperandSlot::Traced(i), face))
                .collect::<Result<_, E>>()?,
        })
    }
}

/// The canonical `Doc` instantiation (the retired `ProfileDesc` seat).
pub type ProfileDoc = crate::doc::Doc<ProfileProgram>;

/// **What a validated replay of a whole program records**: each kernel
/// loop's replay structure record, in drawing order and one per loop,
/// the canonicalization the validation applied, and where each kernel
/// loop and step was written — what [`ProfileProgram::pieces`] names
/// the canonical positions from.
type Replayed = (
    Vec<profile::ReplayStructure>,
    profile::CanonicalStructure,
    WrittenAt,
);

/// **Where each loop and step the kernel draws was written** — the one
/// map from a kernel address to the written one (`docs/PATHS-DESIGN.md`
/// §2 *Composition*: the document's program becomes the kernel's).
///
/// The written address is what a document names: a loop's index in
/// [`ProfileProgram::loops`] and a step's index in its loop's written
/// steps, so [`SlotId::Profile`], [`ProfileProgram::ids`] and
/// [`LoopEntry::authored_steps`] all count written steps. The kernel
/// counts what it draws: a loop's index among the loops it replays and
/// a step's index in that loop's resolved steps, which every record the
/// replay and the validation make is indexed by. A reader holding a
/// kernel index reads its written address here and nowhere else.
///
/// It also holds how many steps each written loop has, so a reader
/// can refuse a map made for another program ([`StepSegmentsError::RecordShape`])
/// and a walk that stops at a kernel loop's end names the written end.
/// Every kernel step names a written step below its loop's count,
/// which [`WrittenAt::new`] checks.
///
/// Made beside the steps by the lowering that makes them, never
/// persisted, and not a cache. The two makers differ at a block
/// ([`LoopEntry::Each`]): [`ProfileProgram::resolve_with`], at
/// values, maps one kernel loop per member, each carrying its member;
/// [`ProfileProgram::walk`], without values, maps one representative
/// kernel loop with an empty member, read as "any member", and
/// [`WrittenAt::block`] says which written loops that reading covers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WrittenAt {
    /// Per written loop, how many steps it has.
    written: Vec<u32>,
    /// Per kernel loop, in drawing order: where it was written.
    loops: Vec<LoopWrittenAt>,
    /// Per written loop, the index it repeats over where it is a block
    /// ([`LoopEntry::Each`]); empty where none is.
    blocks: Vec<Option<VarId>>,
}

/// One kernel loop's written address ([`WrittenAt`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopWrittenAt {
    /// The written loop it draws.
    loop_: u32,
    /// Which member of the written loop it draws, by the value of each
    /// variable that repeats it; empty for a loop drawn once.
    member: crate::names::MemberAt,
    /// Per kernel step, in drawing order: the written step it draws.
    steps: Vec<u32>,
    /// How many steps the written loop has.
    written_steps: u32,
    /// Per kernel step of a loop of the face the profile is drawn on
    /// ([`FaceLoop`]), the side it draws; empty for any other loop.
    sides: Vec<Option<crate::face_loop::FaceSide>>,
}

/// Why [`WrittenAt::new`] refused a map: a kernel loop or step names a
/// written one the map's own counts do not have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrittenAtFault {
    /// Kernel loop `kernel` draws written loop `loop_` of `loops`.
    NoSuchLoop {
        /// The kernel loop.
        kernel: usize,
        /// The written loop it names.
        loop_: u32,
        /// How many written loops the map has.
        loops: usize,
    },
    /// Kernel step `step` of kernel loop `kernel` draws written step
    /// `written` of a loop of `steps`.
    NoSuchStep {
        /// The kernel loop.
        kernel: usize,
        /// The kernel step.
        step: usize,
        /// The written step it names.
        written: u32,
        /// How many steps the written loop has.
        steps: u32,
    },
}

impl core::fmt::Display for WrittenAtFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoSuchLoop {
                kernel,
                loop_,
                loops,
            } => write!(
                f,
                "kernel loop {kernel} draws written loop {loop_}, and the map has {loops} \
                 written loops"
            ),
            Self::NoSuchStep {
                kernel,
                step,
                written,
                steps,
            } => write!(
                f,
                "kernel step {step} of kernel loop {kernel} draws written step {written} of a \
                 loop of {steps} steps"
            ),
        }
    }
}

impl core::error::Error for WrittenAtFault {}

impl WrittenAt {
    /// **A map, checked**: `written` holds each written loop's step
    /// count, and `loops` each kernel loop's written loop, member and
    /// per-kernel-step written step, in drawing order.
    ///
    /// # Errors
    ///
    /// [`WrittenAtFault`] where a kernel loop or step names a written
    /// one past the counts.
    pub fn new(
        written: Vec<u32>,
        loops: Vec<(u32, crate::names::MemberAt, Vec<u32>)>,
    ) -> Result<Self, WrittenAtFault> {
        let mut checked = Vec::with_capacity(loops.len());
        for (kernel, (loop_, member, steps)) in loops.into_iter().enumerate() {
            let Some(&written_steps) = written.get(loop_ as usize) else {
                return Err(WrittenAtFault::NoSuchLoop {
                    kernel,
                    loop_,
                    loops: written.len(),
                });
            };
            if let Some((step, &w)) = steps.iter().enumerate().find(|&(_, &w)| w >= written_steps) {
                return Err(WrittenAtFault::NoSuchStep {
                    kernel,
                    step,
                    written: w,
                    steps: written_steps,
                });
            }
            checked.push(LoopWrittenAt {
                loop_,
                member,
                steps,
                written_steps,
                sides: Vec::new(),
            });
        }
        Ok(Self {
            written,
            loops: checked,
            blocks: Vec::new(),
        })
    }

    /// The map of written loops each drawn once, every step in order:
    /// written loop `i` has `written[i]` steps and is drawn as kernel
    /// loop `i` of `drawn[i]` of them (fewer where its resolution
    /// stopped short).
    pub(crate) fn once(written: Vec<u32>, drawn: &[usize]) -> Self {
        let loops = written
            .iter()
            .zip(drawn)
            .enumerate()
            .map(|(li, (&steps, &n))| LoopWrittenAt::once(program_index(li), n, steps))
            .collect();
        Self {
            written,
            loops,
            blocks: Vec::new(),
        }
    }

    /// **The index written loop `written` repeats over**, where it is a
    /// block ([`LoopEntry::Each`]): its kernel loops are its members,
    /// however many its count gives.
    #[must_use]
    pub fn block(&self, written: u32) -> Option<VarId> {
        self.blocks.get(written as usize).copied().flatten()
    }

    /// **Whether every kernel loop is the written loop of its own
    /// index, drawn once, step for step**: the map of a program with no
    /// block, under which a kernel address is the written one.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        self.blocks.iter().all(Option::is_none)
            && self.loops.len() == self.written.len()
            && self.loops.iter().enumerate().all(|(kernel, at)| {
                at.loop_ as usize == kernel
                    && at.member.is_empty()
                    && at.steps.iter().enumerate().all(|(i, &w)| w as usize == i)
            })
    }

    /// Per kernel loop, in drawing order: where it was written.
    #[must_use]
    pub fn loops(&self) -> &[LoopWrittenAt] {
        &self.loops
    }

    /// Per written loop, how many steps it has.
    #[must_use]
    pub fn written_steps(&self) -> &[u32] {
        &self.written
    }

    /// The written address of kernel loop `kernel`.
    #[must_use]
    pub fn loop_(&self, kernel: usize) -> Option<&LoopWrittenAt> {
        self.loops.get(kernel)
    }

    /// Every kernel loop drawn from written loop `written`, with its
    /// kernel index: none for a loop that draws nothing.
    pub fn kernel_loops(&self, written: u32) -> impl Iterator<Item = (usize, &LoopWrittenAt)> {
        self.loops
            .iter()
            .enumerate()
            .filter(move |(_, at)| at.loop_ == written)
    }

    /// **Whether this map was made for `program`'s written loop
    /// `loop_`**: the map has the loop, at the step count the program
    /// authors it with.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError::NoRecord`] for a loop the map does not
    /// have, [`StepSegmentsError::RecordShape`] for one it counts
    /// differently.
    fn describes(&self, loop_: u32, program: &LoopEntry) -> Result<(), StepSegmentsError> {
        let mapped = *self
            .written
            .get(loop_ as usize)
            .ok_or(StepSegmentsError::NoRecord { loop_ })?;
        let authored = program.authored_steps();
        if mapped as usize != authored {
            return Err(StepSegmentsError::RecordShape {
                loop_,
                authored,
                recorded: mapped as usize,
            });
        }
        Ok(())
    }
}

impl LoopWrittenAt {
    /// The written loop it draws.
    #[must_use]
    pub fn loop_(&self) -> u32 {
        self.loop_
    }

    /// Which member of the written loop it draws; empty for a loop
    /// drawn once.
    #[must_use]
    pub fn member(&self) -> &crate::names::MemberAt {
        &self.member
    }

    /// Per kernel step, in drawing order: the written step it draws.
    #[must_use]
    pub fn steps(&self) -> &[u32] {
        &self.steps
    }

    /// The written step kernel step `kernel` draws.
    #[must_use]
    pub fn step(&self, kernel: usize) -> Option<u32> {
        self.steps.get(kernel).copied()
    }

    /// Every kernel step that draws written step `written`.
    pub fn kernel_steps(&self, written: u32) -> impl Iterator<Item = usize> + '_ {
        self.steps
            .iter()
            .enumerate()
            .filter(move |&(_, &w)| w == written)
            .map(|(k, _)| k)
    }

    /// [`LoopWrittenAt::step`] of a step the map was made beside.
    ///
    /// # Panics
    ///
    /// Where the map has no such step, which only a kernel bug reaches:
    /// the lowering makes one entry beside every step it makes.
    #[track_caller]
    pub(crate) fn written_step(&self, kernel: usize) -> u32 {
        let Some(written) = self.step(kernel) else {
            unreachable!(
                "kernel step {kernel} of written loop {} has no written address: the map \
                 holds {} steps, one beside each step the lowering made",
                self.loop_,
                self.steps.len()
            )
        };
        written
    }

    /// **The member kernel step `kernel` is drawn at**: what a piece the
    /// step owns is spelled with. A loop drawn whole draws every step at
    /// its own member.
    ///
    /// # Panics
    ///
    /// Where the map has no such step, as [`LoopWrittenAt::written_step`].
    #[track_caller]
    pub(crate) fn member_of_step(&self, kernel: usize) -> &crate::names::MemberAt {
        self.written_step(kernel);
        &self.member
    }

    /// **The minted id of the written step kernel step `kernel` draws**,
    /// out of `ids`, the written loop's.
    ///
    /// # Panics
    ///
    /// As [`LoopWrittenAt::written_step`], and where the written loop has
    /// fewer ids than steps, which every door that writes ids refuses
    /// (`ProfileProgram::check_id_shape`).
    #[track_caller]
    pub(crate) fn minted_step(&self, ids: &[StepId], kernel: usize) -> StepId {
        let written = self.written_step(kernel);
        let Some(&step) = ids.get(written as usize) else {
            unreachable!(
                "kernel step {kernel} draws written step {written} of loop {}, which has only {} \
                 minted step ids: there is one id per written step",
                self.loop_,
                ids.len()
            )
        };
        step
    }

    /// **The piece the kernel loop calls `drawn`, as the document names
    /// it**: by the minted id of the written step that owns it, out of
    /// `ids`, the written loop's, and the member it is drawn at.
    ///
    /// # Panics
    ///
    /// As [`LoopWrittenAt::minted_step`].
    #[track_caller]
    pub(crate) fn piece(&self, ids: &[StepId], drawn: &profile::Piece) -> crate::DrawnPiece {
        crate::DrawnPiece {
            step: self.minted_step(ids, drawn.step),
            role: drawn.role,
            member: self.member_of_step(drawn.step).clone(),
        }
    }

    /// [`LoopWrittenAt::written_step`] of a place a walk over the
    /// kernel loop can stop at: a step, or its end, which is the
    /// written loop's end.
    ///
    /// # Panics
    ///
    /// Past the kernel loop's end, which only a kernel bug reaches: a
    /// walk stops at one of its steps or at its end.
    #[track_caller]
    pub(crate) fn written_point(&self, kernel: usize) -> u32 {
        if kernel == self.steps.len() {
            self.written_steps
        } else {
            self.written_step(kernel)
        }
    }

    /// One written loop of `written_steps` steps drawn once: kernel
    /// step `i` draws written step `i`, for each of its `steps` steps.
    pub(crate) fn once(loop_: u32, steps: usize, written_steps: u32) -> Self {
        Self {
            loop_,
            member: crate::names::MemberAt::new(),
            steps: (0..steps).map(program_index).collect(),
            written_steps,
            sides: Vec::new(),
        }
    }

    /// One loop of a face, written loop `loop_` in one step, drawn as
    /// `sides` says each kernel step draws.
    pub(crate) fn of_face(loop_: u32, sides: Vec<Option<crate::face_loop::FaceSide>>) -> Self {
        Self {
            loop_,
            member: crate::names::MemberAt::new(),
            steps: vec![0; sides.len()],
            written_steps: 1,
            sides,
        }
    }

    /// **The side of a face that kernel step `kernel` draws**, where this
    /// is a loop of the face the profile is drawn on.
    pub(crate) fn side(&self, kernel: usize) -> Option<&crate::face_loop::FaceSide> {
        self.sides.get(kernel)?.as_ref()
    }

    /// Whether this is a loop of the face the profile is drawn on.
    pub(crate) fn is_of_face(&self) -> bool {
        !self.sides.is_empty()
    }
}

/// **A program resolved**: the kernel's loops, and where each of their
/// loops and steps was written ([`WrittenAt`]).
#[derive(Debug, Clone)]
pub struct ResolvedProgram<T: geom_core::Real> {
    /// Per kernel loop, its steps in drawing order.
    pub loops: Vec<Vec<Step<T>>>,
    /// Where each was written.
    pub written: WrittenAt,
}

// ------------------------------------------------------------------
// The payload trait (Node<P> genericity's seam)
// ------------------------------------------------------------------

/// One argument of a program ([`ArgRow`]), at its `(loop, step)`.
pub type PlacedArg<'a, S, R> = ((u32, u32), ArgRow<&'a S, &'a R>);

/// **A payload's slot table, in one slot form**: every slot value it
/// holds, keyed by its `(loop, step, arg)` address, in that
/// deterministic order. `Node::Profile` reads its slots, and answers
/// `SlotId::Profile { loop_, step, arg }`, from these rows alone. A
/// payload's rows carry no other kind of address, so a profile node
/// cannot answer another node kind's slot. A payload with no program
/// has none.
pub trait SlotPayload<S> {
    /// The rows, shared.
    fn rows(&self) -> Vec<((u32, u32, StepArg), &S)> {
        Vec::new()
    }
    /// The rows of [`SlotPayload::rows`], exclusive: the same rows, in
    /// the same order.
    fn rows_mut(&mut self) -> Vec<((u32, u32, StepArg), &mut S)> {
        Vec::new()
    }
    /// **Every argument of the program**, each at its loop and step, in
    /// slot order: the numbers and the points interleaved as the steps
    /// hold them, so a reader that lists a point's coordinates where the
    /// point is asks this and not [`Self::rows`].
    fn args(&self) -> Vec<PlacedArg<'_, S, S::Read>>
    where
        S: crate::expr::Slot,
    {
        let numbers = self.rows().into_iter();
        numbers
            .map(|((loop_, step, arg), e)| ((loop_, step), ArgRow::Number(arg, e)))
            .collect()
    }
    /// **The operands it reads**, each at its seat, in seat order: a
    /// profile drawn on a frame reads the frame and its traced faces
    /// ([`DrawnOn`]). A payload that reads nothing has none.
    fn read_rows(&self) -> Vec<(crate::OperandSlot, &S::Read)>
    where
        S: crate::expr::Slot,
    {
        Vec::new()
    }
    /// [`SlotPayload::read_rows`], exclusive: the same rows, in the same
    /// order.
    fn read_rows_mut(&mut self) -> Vec<(crate::OperandSlot, &mut S::Read)>
    where
        S: crate::expr::Slot,
    {
        Vec::new()
    }
}

/// What `Node<P>` needs from a profile payload so slot addressing and
/// the door check stay generic (`Doc<P>` keeps its fake test
/// payloads — the defaults are the slot-free, check-free behavior the
/// retired opaque payload had). `Serialize`, because the insert door
/// mints a node's id from the node's bytes, payload included
/// ([`crate::mint::Mint`]).
pub trait ProfilePayload: serde::Serialize + SlotPayload<VarId> {
    /// **The payload this one is authored as**: the same program, its
    /// slots holding the formulas an edit carries ([`crate::Formula`]).
    /// The edit door lowers it ([`ProfilePayload::lower`]); re-authoring
    /// goes back ([`ProfilePayload::authored_with`]).
    type Authored: SlotPayload<crate::Formula>
        + Clone
        + core::fmt::Debug
        + PartialEq
        + serde::Serialize;
    /// **The stored payload `authored` lowers to**: every slot through
    /// `f`, every read through `read` (handed its seat, in
    /// [`SlotPayload::read_rows`]' order), everything else kept.
    ///
    /// # Errors
    ///
    /// `f`'s or `read`'s first refusal.
    fn lower<E>(
        authored: &Self::Authored,
        f: &mut dyn FnMut(&crate::Formula) -> Result<VarId, E>,
        read: &mut dyn FnMut(crate::OperandSlot, &crate::Operand) -> Result<VarId, E>,
    ) -> Result<Self, E>
    where
        Self: Sized;
    /// **The document as the evaluator reads it**, where this is the
    /// payload it evaluates; `None` for any other, which no replay
    /// reads.
    fn evaluable(doc: &crate::doc::Doc<Self>) -> Option<&crate::doc::Doc<ProfileProgram>>
    where
        Self: Sized,
    {
        let _ = doc;
        None
    }
    /// **This payload re-authored**, every slot written by `reader`,
    /// handed the slot's variable and the dimension its argument is
    /// read at, and every read by `operand`.
    fn authored_with(
        &self,
        reader: &mut dyn FnMut(VarId, Dimension) -> crate::Formula,
        operand: &mut dyn FnMut(VarId) -> crate::Operand,
    ) -> Self::Authored;
    /// **What of this program no edit can be on the way to**: the one
    /// question the edit door and the load door ask a profile's program
    /// (`[recipe.doors]`; [`ProfileProgram::door_fault`]). The order of
    /// a chain's steps is not asked: they are written one at a time, so
    /// whether they make an outline yet is evaluation's to judge. A
    /// payload with no program has nothing to ask.
    ///
    /// # Errors
    ///
    /// As [`ProfileProgram::door_fault`].
    fn door_fault(&self) -> Result<(), ProgramRefusal> {
        Ok(())
    }
    /// **Its blocks** ([`LoopEntry::Each`]): each written loop that
    /// is one, with the index it takes whole. The rows of such a loop
    /// ([`SlotPayload::rows`], at that loop) reach every other index
    /// they read and not this one (DESIGN `[repetition]`). A payload
    /// with no program has none.
    fn blocks(&self) -> Vec<(u32, VarId)> {
        Vec::new()
    }

    /// **Whether this program is a path's** ([`crate::Node::Path`]):
    /// one chain, drawn on no frame. Asked by the edit and load doors of
    /// a path node in place of [`ProfilePayload::door_fault`], and like
    /// it, not of the chain's steps: whether they end open at a leg end
    /// is evaluation's. A payload with no program has nothing to ask.
    ///
    /// # Errors
    ///
    /// [`ProgramRefusal::NotAPath`].
    fn path_fault(&self) -> Result<(), ProgramRefusal> {
        Ok(())
    }
    /// **The loops this payload holds**, program order — the
    /// content [`crate::DocEdit::SetProgram`] replaces. `None` for a
    /// payload with no program, which is every `Doc<P>` test payload.
    fn loops(&self) -> Option<&[LoopEntry]> {
        None
    }
    /// **Every authored step's minted id**, per loop, program order —
    /// what the whole-program edit door keeps and drops. `None` for a
    /// payload with no program.
    fn step_ids(&self) -> Option<&[Vec<StepId>]> {
        None
    }
    /// **This payload with its loops and their step ids replaced
    /// whole**: the
    /// value the whole-program edit door writes. `None` where there is
    /// no program to replace, which is the same payloads
    /// [`ProfilePayload::loops`] answers `None` for.
    fn with_program(&self, _loops: Vec<LoopEntry>, _ids: Vec<Vec<StepId>>) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }
    /// **Mints an id for every authored step** of this payload from the
    /// document's mint ([`crate::mint::Mint`]), after the insert door minted
    /// the payload's node from it: the insert door's half of N1's
    /// minting. A payload with no program mints nothing.
    ///
    /// # Errors
    ///
    /// [`StepIdFault::Preminted`] where the program already carries
    /// ids; the mint's own refusals.
    fn mint_step_ids(&mut self, _mint: &mut crate::mint::Mint) -> Result<(), StepIdFault> {
        Ok(())
    }
    /// **This payload drawn on `on`**, its loops and step ids kept: the
    /// value [`crate::DocEdit::SetDrawnOn`] writes. `None` for a payload
    /// that carries no frame.
    fn with_drawn_on(&self, _on: Option<DrawnOn>) -> Option<Self>
    where
        Self: Sized,
    {
        None
    }
    /// **The partition this program's structure draws at generic
    /// values** — [`ProfileProgram::partition`], read off the program
    /// alone, as far as its steps follow one another. Empty for a payload with no program. Required, so a
    /// payload that holds a program cannot answer that it draws nothing
    /// by omission.
    ///
    /// # Errors
    ///
    /// [`ProfileProgram::partition`]'s refusals.
    fn partition(&self) -> Result<ProfilePartition, ProgramRefusal>;
}

/// **The partition a program's structure draws at generic values**
/// (REFERENCES.md DM7): its pieces, the walls a sweep builds over its
/// runs (`names/README.md`, N1 "Swept walls over a run"), the corners
/// between them, where the sweep's struts and vertices are, and the
/// steps that open its loops, which its caps are named by.
/// It is read off the program's shape ([`profile::ChainShape`]) and no
/// value: a run is a maximal chain of pieces each of which continues
/// the one before by construction, spelled in drawing order, and a
/// piece counts as drawn where a `Zero` fit could leave it undrawn. A
/// run that is a whole loop of two pieces or more, a split circle,
/// keeps its stations, as the sweep does: one wall per piece, and a
/// corner at each.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfilePartition {
    pieces: std::collections::BTreeSet<crate::ProfileEdgeRef>,
    /// The straight ones among `pieces`: every other is an arc.
    straight: std::collections::BTreeSet<crate::ProfileEdgeRef>,
    walls: std::collections::BTreeSet<crate::PieceRun>,
    corners: std::collections::BTreeSet<crate::ProfileVertexRef>,
    /// The step that opens each loop. Which loops bound a region from
    /// outside is their values' to say, so a cap over a loop drawn inside
    /// another is held here and resolves `Vanished` at evaluation.
    openings: std::collections::BTreeSet<StepId>,
    /// The steps of each block ([`LoopEntry::Each`]), with the index
    /// it repeats over: their pieces are held once, spelled with no
    /// member, and stand for the piece of every member.
    blocks: std::collections::BTreeMap<StepId, VarId>,
    /// The step of each loop of the face the profile is drawn on
    /// ([`FaceLoop`]): its pieces are the body's to list.
    of_face: std::collections::BTreeSet<StepId>,
}

/// One piece a program's walk schedules ([`ProfileProgram::drawn`]).
struct Drawn {
    piece: crate::ProfileEdgeRef,
    /// Whether it continues the one before it by construction (the last,
    /// for the first).
    continues: bool,
    /// Whether it is straight.
    straight: bool,
}

impl ProfilePartition {
    /// One loop's pieces, in drawing order.
    fn add_loop(&mut self, drawn: &[Drawn]) {
        let n = drawn.len();
        let whole = n >= 2 && drawn.iter().all(|d| d.continues);
        let starts: Vec<usize> = (0..n).filter(|&k| whole || !drawn[k].continues).collect();
        for (i, &first) in starts.iter().enumerate() {
            let end = starts.get(i + 1).copied().unwrap_or(starts[0] + n);
            let mut run: Vec<usize> = (first..end).map(|k| k % n).collect();
            // N1's spelling, `LoopAnchor::run`'s: by drawing order, so a
            // run wrapping through the loop's start begins at its first
            // piece after the start vertex.
            run.sort_unstable();
            self.walls.extend(crate::PieceRun::new(
                run.into_iter().map(|k| drawn[k].piece.clone()).collect(),
            ));
            // A program's pieces are its steps', and every one starts at a
            // corner of its own.
            self.corners.extend(drawn[first].piece.start());
        }
        self.pieces.extend(drawn.iter().map(|d| d.piece.clone()));
        let straight = drawn.iter().filter(|d| d.straight);
        self.straight.extend(straight.map(|d| d.piece.clone()));
    }

    /// **Every piece the structure can draw**, a block's spelled with no
    /// member. One may go undrawn at the program's values (a run that fits
    /// `Zero`, a block at count 0): what the values draw is
    /// [`ProfileProgram::pieces`]. The set's order is not the drawing
    /// order.
    #[must_use]
    pub fn possible_pieces(&self) -> &std::collections::BTreeSet<crate::ProfileEdgeRef> {
        &self.pieces
    }

    /// **Whether `piece`, one this partition holds, is straight**: `None`
    /// for a piece it does not hold ([`Self::denotes`]).
    pub(crate) fn straight(&self, piece: &crate::pose2::DrawnPiece) -> Option<bool> {
        let written = self.written(&crate::names::Referent::Piece(piece.clone().into()))?;
        let crate::names::Referent::Piece(bare) = written else {
            unreachable!("a piece is written as a piece")
        };
        self.pieces
            .contains(&bare)
            .then(|| self.straight.contains(&bare))
    }

    /// Whether this partition holds what `referent` denotes. A piece
    /// of a block's step is held at any member of the block's index,
    /// which no value-free reading can bound: a member past the count
    /// resolves `Vanished` at evaluation. So is any piece, wall or corner
    /// of a face's loop that is said by edges, which the body alone lists;
    /// no drawn role of its step is.
    pub(crate) fn denotes(&self, referent: &crate::names::Referent) -> bool {
        if let Some(steps) = said_by_edges(referent) {
            return steps.iter().all(|step| self.of_face.contains(step));
        }
        let Some(written) = self.written(referent) else {
            return false;
        };
        match &written {
            crate::names::Referent::Piece(piece) => self.pieces.contains(piece),
            crate::names::Referent::Wall(run) => self.walls.contains(run),
            crate::names::Referent::Corner(vertex) => self.corners.contains(vertex),
            crate::names::Referent::Region(region) => region
                .step()
                .is_some_and(|step| self.openings.contains(&step)),
        }
    }

    /// `referent` as this partition spells it: each piece of a block's
    /// step with its member taken off, where it is one member of the
    /// block's index; `None` where a piece's member is not the one its
    /// step is drawn under (a member on a step drawn once, a block's
    /// step under another index or none).
    fn written(&self, referent: &crate::names::Referent) -> Option<crate::names::Referent> {
        let fits = |step: StepId, member: &crate::names::MemberAt| match (
            self.blocks.get(&step),
            member.as_slice(),
        ) {
            (None, []) => true,
            (Some(&index), &[(k, _)]) => k == index,
            _ => false,
        };
        let bare = |piece: crate::ProfileEdgeRef| match piece {
            crate::ProfileEdgeRef::Piece { step, role, member } => {
                fits(step, &member).then_some(crate::ProfileEdgeRef::Piece {
                    step,
                    role,
                    member: Vec::new(),
                })
            }
            section @ crate::ProfileEdgeRef::Section { .. } => Some(section),
            // `said_by_edges` answers for a referent said by edges, and one
            // said by an edge and a drawn piece both is no program's.
            crate::ProfileEdgeRef::Edge { .. } => None,
        };
        Some(match referent {
            crate::names::Referent::Piece(piece) => {
                crate::names::Referent::Piece(bare(piece.clone())?)
            }
            crate::names::Referent::Wall(run) => {
                // A wall is one member's: its authored pieces share one
                // member. (A section piece is a tube's, which no
                // program draws, so it denotes nothing here either way.)
                let mut members = run.pieces().iter().filter_map(|p| match p {
                    crate::ProfileEdgeRef::Piece { member, .. } => Some(member),
                    crate::ProfileEdgeRef::Section { .. } | crate::ProfileEdgeRef::Edge { .. } => {
                        None
                    }
                });
                if let Some(first) = members.next()
                    && !members.all(|m| m == first)
                {
                    return None;
                }
                crate::names::Referent::Wall(run.try_map(|p| bare(p.clone()).ok_or(())).ok()?)
            }
            crate::names::Referent::Corner(vertex) => {
                crate::names::Referent::Corner(bare(vertex.piece())?.start()?)
            }
            crate::names::Referent::Region(region) => {
                crate::names::Referent::Region(match region {
                    crate::RegionRef::Drawn { step, member } => {
                        fits(*step, member).then_some(crate::RegionRef::Drawn {
                            step: *step,
                            member: Vec::new(),
                        })?
                    }
                    crate::RegionRef::Section => crate::RegionRef::Section,
                })
            }
        })
    }
}

/// The steps of a referent said by a face's edges alone
/// ([`crate::ProfileEdgeRef::Edge`]); `None` for any other.
fn said_by_edges(referent: &crate::names::Referent) -> Option<Vec<StepId>> {
    let step = |piece: &crate::ProfileEdgeRef| match piece {
        crate::ProfileEdgeRef::Edge { step, .. } => Some(*step),
        crate::ProfileEdgeRef::Piece { .. } | crate::ProfileEdgeRef::Section { .. } => None,
    };
    match referent {
        crate::names::Referent::Piece(piece) => Some(vec![step(piece)?]),
        crate::names::Referent::Wall(run) => run.pieces().iter().map(step).collect(),
        crate::names::Referent::Corner(crate::ProfileVertexRef::Between { step, .. }) => {
            Some(vec![*step])
        }
        crate::names::Referent::Corner(
            crate::ProfileVertexRef::Piece { .. } | crate::ProfileVertexRef::Section { .. },
        )
        // A region is said by the step that opens it, a face's loop's too.
        | crate::names::Referent::Region(_) => None,
    }
}

/// A typed program refusal (`EditError`'s payload, and
/// [`ProfileProgram::pieces`]'s).
///
/// The resolve and validate classes carry their causes UNALTERED
/// (`EvalError`/`ProfileError` are `PartialEq`, as `EditError`
/// requires). The geometry-replay class cannot carry its cause whole:
/// `profile::PathError` is generic in the evaluation scalar and its
/// arms carry scalar payloads, and `Real` omits comparison. A derived
/// `PartialEq` would not be unavailable so much as useless — it would
/// exist only where the scalar supplies equality on its own, which is
/// `f64` and neither `Interval` nor `Dual`, and even at `f64` it is
/// float `==`, non-reflexive at the poison value `Real`'s totality
/// contract promises. [`ProgramRefusal::Geometry`] therefore
/// carries the part that does compare — `profile::PathErrorKind`, the
/// refusal's class — beside the driver's rendered sentence and the
/// typed coordinates. **The class is the typed interface; the prose is
/// for a reader.** A consumer asking WHICH geometry refusal fired
/// matches that variant's `kind` and never the string.
/// The full typed error remains the EVALUATION surface's contract
/// (`NodeErrorKind` carries it unaltered).
#[derive(Debug, Clone, PartialEq)]
pub enum ProgramRefusal {
    /// A program expression failed to resolve at f64 (unknown param,
    /// dimension drift, non-finite result).
    Resolve {
        /// The failing slot.
        slot: SlotId,
        /// The evaluator's refusal, unaltered.
        source: EvalError,
    },
    /// A step does not follow the one before it, or the chain ends
    /// before it closes.
    Transition {
        /// The loop whose replay refused.
        loop_: u32,
        /// The offending step index (one past the end for an unclosed
        /// chain).
        step: u32,
        /// The tip's lattice state.
        state: profile::TipState,
        /// The ill-typed verb, `None` for end-of-program.
        verb: Option<profile::Verb>,
    },
    /// The steps walk the lattice, and the replay refuses their order
    /// at every value (`profile::OrderFault`): an arc leg off a
    /// fillet's open arrival, a seam fillet over an arc first side, a
    /// chain closed by its first leg, a `circle_split` count outside
    /// `2..=u32::MAX`.
    Order {
        /// The loop.
        loop_: u32,
        /// The offending step.
        step: u32,
        /// Which refusal — the typed half.
        kind: profile::PathErrorKind,
        /// The replay's own sentence for it.
        rendered: String,
    },
    /// The chain is well-typed but the geometry refuses under the
    /// binding asked (V1 class 2 — legal at rest).
    Geometry {
        /// The loop whose replay refused.
        loop_: u32,
        /// The offending step index.
        step: u32,
        /// Which geometry refusal fired — the typed half, and the one
        /// a consumer branches on.
        kind: profile::PathErrorKind,
        /// The driver's rendered refusal, for a reader. Carries the
        /// scalar payloads `kind` drops; never an interface.
        rendered: String,
    },
    /// The replayed loops refused profile validation under the binding
    /// asked (also V1 class 2).
    Validate(profile::ProfileError),
    /// The program carries no step ids, so its pieces have no names:
    /// ids are minted by the document's insert door, and a program
    /// outside a document has none (`names/README.md`, "N1, the
    /// profile pieces"). Answered only by [`ProfileProgram::pieces`].
    Unminted,
    /// The program's ids are not one list per loop and one id per
    /// authored step ([`StepIdFault::LoopCount`],
    /// [`StepIdFault::Shape`]), so they name no step reliably.
    /// Answered only by [`ProfileProgram::pieces`].
    StepIds(StepIdFault),
    /// A step lowering against the pen refused: outside an evaluation,
    /// [`crate::trace::TraceStepFault::Unevaluated`].
    Trace(crate::trace::TraceRefusal),
    /// A block ([`LoopEntry::Each`]) resolved with no document, which
    /// alone lists its members: the program's pieces at values are an
    /// evaluation's to read.
    Unlisted {
        /// The written loop the block is.
        loop_: u32,
        /// Its index.
        index: VarId,
    },
    /// A block's index is no index the document declares.
    NotAnIndex {
        /// The written loop the block is.
        loop_: u32,
        /// What it names.
        var: VarId,
    },
    /// In a profile holding a block over `index`, a read outside the
    /// block's braces that reaches `index` (`docs/PATHS-DESIGN.md` §2
    /// *Composition*: "a read of `k` outside the braces, in a profile
    /// that has them, refuses"). The read would make the profile one
    /// per value while the block takes the index whole.
    StrayIndexRead {
        /// The index.
        index: VarId,
        /// Where it is read.
        seat: StraySeat,
    },
    /// A path node's program is not one chain drawn on no frame
    /// ([`ProfilePayload::path_fault`]).
    NotAPath(PathFault),
    /// A loop of the face the profile is drawn on ([`FaceLoop`]) that has
    /// no such face, or that was resolved outside an evaluation.
    FaceLoop(crate::face_loop::FaceLoopRefusal),
}

/// **Why a program is not a path's** ([`ProgramRefusal::NotAPath`]):
/// a path is one open chain of legs whose numbers are read only
/// against each other (D10 `[variables.kinds]`, `Path`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathFault {
    /// The program holds a number of loops other than one.
    LoopCount {
        /// How many it holds.
        loops: usize,
    },
    /// The one loop is a complete-loop form (`circle`, `circle_split`
    /// or `rectangle`), which is closed.
    CompleteLoop,
    /// The program is drawn on a frame.
    DrawnOn,
    /// The one loop is a block ([`LoopEntry::Each`]), which draws a
    /// loop per member.
    Block,
    /// The one loop is a face's ([`LoopEntry::OfFace`]), which is closed.
    OfFace,
}

impl core::fmt::Display for PathFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::LoopCount { loops } => {
                write!(
                    f,
                    "a path is one chain of legs, and this program holds {loops} loops"
                )
            }
            Self::CompleteLoop => f.write_str(
                "a path is an open chain of legs, and a circle, split circle or rectangle is a \
                 closed loop",
            ),
            Self::DrawnOn => f.write_str(
                "a path is drawn on no frame: its numbers are read only against each other",
            ),
            Self::Block => f.write_str(
                "a path is one chain of legs, and this program repeats a loop, one per member",
            ),
            Self::OfFace => f.write_str(
                "a path is an open chain of legs, and a loop of a face is a closed loop",
            ),
        }
    }
}

// LIB-DOORS F6 (reopened on review): a human-readable rendering. Each
// arm names the failing stage and then forwards its payload's own
// prose — the geometry class the driver's rendered refusal, the
// validate class `ProfileError`'s `Display`. `Resolve` states its
// problem instead because `EvalError` has no `Display` to forward;
// `Transition` holds a lattice state rather than a refusal, and renders
// through [`write_lattice`].
impl crate::Say for ProgramRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Resolve { slot, .. } => {
                write!(
                    f,
                    "a program expression failed to resolve at slot {}",
                    // The program alone does not say whose it is.
                    slot.label(profile::ReadAs::Loops)
                )
            }
            Self::Transition {
                loop_,
                step,
                state,
                verb,
            } => write_lattice(f, *loop_, *step, *state, *verb),
            Self::Geometry {
                loop_,
                step,
                rendered,
                ..
            }
            | Self::Order {
                loop_,
                step,
                rendered,
                ..
            } => {
                // A refusal about an earlier step than the one raising
                // it opens on the step it names, so it is not named twice.
                if rendered.starts_with(&format!("step {step}'s ")) {
                    write!(f, "loop {loop_}: {rendered}")
                } else {
                    write!(f, "loop {loop_} step {step}: {rendered}")
                }
            }
            Self::Validate(e) => write!(f, "the replayed loops failed profile validation: {e}"),
            Self::Unminted => f.write_str(
                "the program carries no step ids, so its pieces have no names; a document's \
                 insert door mints them",
            ),
            Self::StepIds(fault) => say!(
                f,
                "the program's step ids are refused: ",
                crate::spoken::Said(fault, by)
            ),
            Self::Trace(refusal) => write!(f, "{refusal}"),
            Self::Unlisted { loop_, index } => say!(
                f,
                format_args!("loop {loop_} repeats over "),
                by.var_as("index", *index),
                ", whose members only a document lists, and this program was resolved with none"
            ),
            Self::NotAnIndex { loop_, var } => say!(
                f,
                format_args!("loop {loop_} repeats over "),
                by.said_var(*var),
                ", which is no index. Recourse: repeat over an index the document declares"
            ),
            Self::StrayIndexRead { index, seat } => say!(
                f,
                format_args!("{seat} reads "),
                by.var_as("index", *index),
                " outside the braces of the block that repeats over it, so the profile would be \
                 one per value while the block draws every value in one. Recourse: move the read \
                 inside the braces, or read another value"
            ),
            Self::NotAPath(fault) => write!(f, "{fault}"),
            Self::FaceLoop(refusal) => say!(f, crate::spoken::Said(refusal, by)),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for ProgramRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for ProgramRefusal {}

/// **Where a stray read of a block's index sits**
/// ([`ProgramRefusal::StrayIndexRead`]): a step's argument outside the
/// braces, or a read the profile is drawn on (its frame, a traced
/// face), which no braces hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StraySeat {
    /// A step's argument.
    Slot(SlotId),
    /// An operand the profile reads ([`DrawnOn`]).
    Operand(crate::OperandSlot),
}

impl core::fmt::Display for StraySeat {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // Only a profile's program holds a block.
            Self::Slot(slot) => write!(f, "slot {}", slot.label(profile::ReadAs::Loops)),
            Self::Operand(crate::OperandSlot::Frame) => f.write_str("the frame it is drawn on"),
            Self::Operand(crate::OperandSlot::Traced(i)) => write!(f, "traced face {i}"),
            Self::Operand(slot @ crate::OperandSlot::HoleEdge(_)) => write!(f, "{slot}"),
            Self::Operand(other) => write!(f, "the read at {other}"),
        }
    }
}

/// The sentence for a step order the chain lattice refuses,
/// [`ProgramRefusal::Transition`]'s, as evaluation says one
/// ([`profile::path::words::Order`]). The verb is the
/// transition table's, a step found from the pen named by the verb it
/// lowers to ([`crate::step_handle::step_kernel`]); the pen's own
/// refusals ([`crate::trace::pen_order`]) stand ahead of the lattice's
/// at those steps.
pub(crate) fn write_lattice(
    f: &mut dyn core::fmt::Write,
    loop_: u32,
    step: u32,
    state: profile::TipState,
    verb: Option<profile::Verb>,
) -> core::fmt::Result {
    let order = profile::path::words::Order {
        step: step as usize,
        state,
        verb,
        after: None,
        read: profile::ReadAs::Loops,
    };
    write!(
        f,
        "loop {loop_}{order}. {}",
        crate::sentence::Recourse(order.recourse())
    )
}

/// One kernel loop's written program and replay record, checked
/// against each other — what [`ProfileProgram::checked_records`] hands
/// its two doors so they answer through ONE permutation.
pub(crate) struct CheckedRecords<'p, 'r> {
    /// The written loop.
    program: &'p LoopEntry,
    /// Where the kernel loop's steps were written.
    written: &'r LoopWrittenAt,
    /// The kernel loop's replay record: the per-step spans and the
    /// per-radius emissions.
    replay: &'r profile::ReplayStructure,
    /// How many segments the loop has.
    segments: usize,
}

/// [`CheckedRecords`] with the loop's place in the published
/// numbering: what [`ProfileProgram::checked_records`] hands its two
/// doors, and the only thing that mints a published ref, so a ref
/// minted without an anchor is not a state the types admit.
struct AnchoredRecords<'p, 'r> {
    /// The loop's records, checked for shape.
    records: CheckedRecords<'p, 'r>,
    /// The loop's position in the CANONICAL loop order (region by
    /// region, each outer loop and then its holes) — the loop index published names
    /// carry.
    canonical_loop: u32,
    /// The loop's naming anchor, kernel segment ↔ canonical segment,
    /// read off canonicalization's own record.
    anchor: LoopAnchor,
}

impl<'p, 'r> CheckedRecords<'p, 'r> {
    /// The record, the map it was made beside, and the program, checked
    /// for SHAPE, in two steps. The map must count the written loop's
    /// steps as `program` authors them: a record and its map from
    /// another program, or from this one before an edit, can agree
    /// with each other and not with it. And the record must be as long
    /// as the kernel loop the map says was drawn, which is what makes a
    /// kernel step index mean the same thing on both sides. Either
    /// failing, every answer read through the record would be about
    /// somebody else's program. The profile side guards its own records
    /// this way (`StructureRefusal::shape`).
    ///
    /// `segments` is how many segments the loop the record describes
    /// has — the length of the canonical loop its segments index into
    /// ([`ProfileProgram::checked_records`]), which canonicalization
    /// reindexes exactly from the replayed one and never lengthens.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError::RecordShape`] where the map counts the
    /// written loop's steps differently from `program`, or the record
    /// and the map count the kernel loop's steps differently.
    pub(crate) fn new(
        program: &'p LoopEntry,
        written: &'r LoopWrittenAt,
        replay: &'r profile::ReplayStructure,
        segments: usize,
    ) -> Result<Self, StepSegmentsError> {
        let authored = program.authored_steps();
        if written.written_steps as usize != authored {
            return Err(StepSegmentsError::RecordShape {
                loop_: written.loop_,
                authored,
                recorded: written.written_steps as usize,
            });
        }
        let drawn = written.steps.len();
        if replay.step_count != drawn {
            return Err(StepSegmentsError::RecordShape {
                loop_: written.loop_,
                authored: drawn,
                recorded: replay.step_count,
            });
        }
        Ok(Self {
            program,
            written,
            replay,
            segments,
        })
    }
}

impl CheckedRecords<'_, '_> {
    /// The recorded segments of every kernel step drawing written step
    /// `step` — the pieces it owns ([`profile::ReplayStructure::owned`])
    /// — each checked against the loop's length.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError::NoSuchStep`] where the written loop has no
    /// such step, [`StepSegmentsError::SpanOffTheLoop`] where a segment
    /// lies past the loop's last.
    pub(crate) fn segments_of(&self, step: u32) -> Result<Vec<usize>, StepSegmentsError> {
        let steps = self.program.authored_steps();
        if step as usize >= steps {
            return Err(StepSegmentsError::NoSuchStep { steps });
        }
        self.written
            .kernel_steps(step)
            .flat_map(|k| self.replay.owned(k))
            .map(|segment| {
                if segment >= self.segments {
                    return Err(StepSegmentsError::SpanOffTheLoop {
                        step,
                        end: segment + 1,
                        segments: self.segments,
                    });
                }
                Ok(segment)
            })
            .collect()
    }
}

impl AnchoredRecords<'_, '_> {
    /// The published ref naming KERNEL segment `segment` of this loop:
    /// the canonical segment it is. Published names carry canonical
    /// indices, and the canonical start is the authored one, so the
    /// hop is the identity for a loop authored in its canonical sense
    /// and the reflection `s ↦ n − 1 − s` for one authored against it
    /// — read off the anchor, which
    /// [`ProfileProgram::checked_records`] reads off canonicalization's
    /// own record of the permutation.
    ///
    /// The BOUND is the caller's, because the two callers hold
    /// different facts and owe the reader different sentences: a step's
    /// segment is checked by [`CheckedRecords::segments_of`] and an emission by
    /// the arm that reads it. Both check before they get here, so a
    /// segment past the end is a caller that forgot — the assertion
    /// below, not a refusal this function invents a payload for.
    fn edge_of(&self, segment: usize) -> CanonicalSegment {
        debug_assert!(
            segment < self.records.segments,
            "an unchecked segment reached `edge_of`: {segment} of {}",
            self.records.segments
        );
        CanonicalSegment {
            loop_index: self.canonical_loop,
            segment: self.anchor.canonical_segment(program_index(segment)),
        }
    }

    /// Every published ref of written step `step`'s recorded segments —
    /// ONE walk over checked segments, which is what both of the doors
    /// below answer a step-addressed question through.
    ///
    /// # Errors
    ///
    /// [`CheckedRecords::segments_of`]'s.
    fn edges_of_step(&self, step: u32) -> Result<Vec<CanonicalSegment>, StepSegmentsError> {
        Ok(self
            .records
            .segments_of(step)?
            .into_iter()
            .map(|s| self.edge_of(s))
            .collect())
    }
}

/// Why [`ProfileProgram::profile_edges_of`] could not name a
/// step's profile edges.
///
/// Every arm is a question the door cannot answer, not a geometry that
/// refused: an address this program does not have, or a record that
/// does not describe this program. There is no arm for "probably
/// these" — a map that guessed would be exactly the second derivation
/// the door exists to replace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepSegmentsError {
    /// The program has no such loop.
    NoSuchLoop {
        /// How many loops it does have.
        loops: usize,
    },
    /// The loop has no such step. Carrier forms (`circle`,
    /// `circle_split`) have exactly one, numbered 0 — the same step the
    /// slot vocabulary addresses their arguments at.
    NoSuchStep {
        /// How many steps the written loop has.
        steps: usize,
    },
    /// The structure record does not cover this loop at all: it
    /// describes a different program, or a shorter one.
    NoRecord {
        /// The program loop asked about.
        loop_: u32,
    },
    /// The record, or the map it was made beside ([`WrittenAt`]),
    /// describes a different NUMBER of steps than the program draws the
    /// loop with, so no step index means the same thing on both sides
    /// and a step-addressed answer would be an answer about somebody
    /// else's program. The profile side refuses a record of the wrong
    /// shape the same way (`StructureRefusal::shape`).
    RecordShape {
        /// The program loop asked about.
        loop_: u32,
        /// How many steps the program draws the loop with, counted
        /// where the two disagree: its written steps against the map's
        /// count of them, or, where those agree, the kernel steps the
        /// map draws them as against the record's.
        authored: usize,
        /// How many the record, or its map, describes on the same side.
        recorded: usize,
    },
    /// The structure record's containments nest no profile, so it orders
    /// no canonical loops and nothing says which refs the walls were
    /// named with.
    LoopOrder {
        /// The first loop whose containers do not nest.
        loop_index: usize,
    },
    /// The record credits a segment to a radius argument the step it
    /// names does not hold — a `CarrierRadius` on a step whose spec
    /// carries a centre, say.
    /// Like [`StepSegmentsError::RecordShape`], it says the record and
    /// the program are not about the same thing; unlike it, the
    /// cardinalities agree and the disagreement is one emission's.
    RadiusNotAnArgument {
        /// The step the emission names.
        step: u32,
        /// The argument role it claims that step's radius drew with.
        arg: StepArg,
    },
    /// The record credits a radius argument with a segment the loop
    /// does not have. Its span twin is
    /// [`StepSegmentsError::SpanOffTheLoop`]; they are two arms
    /// because an emission names ONE segment and a span a RANGE, and a
    /// reader chasing either wants the number the record actually
    /// carried rather than a range synthesised around it.
    EmissionOffTheLoop {
        /// The step the emission names.
        step: u32,
        /// The argument role it credits.
        arg: StepArg,
        /// The segment it claims that argument drew.
        segment: usize,
        /// How many segments the loop has.
        segments: usize,
    },
    /// The loop is a CARRIER form — one step, one radius, the whole
    /// boundary — and the record handed in carries per-radius
    /// emissions. A carrier form emits none: `circle` and
    /// `circle_split` mint their structure directly and their radius
    /// is a per-LOOP fact. So the record is a chain's, and like
    /// [`StepSegmentsError::RecordShape`] it says the record and the
    /// program are not about the same thing.
    CarrierRecordsEmissions {
        /// The program loop asked about.
        loop_: u32,
        /// How many emissions the record carries for it.
        emissions: usize,
    },
    /// The record credits a radius emission to a step past the end of
    /// the steps it records for the loop, which no step drew: the
    /// emission and the spans are not about the same steps.
    EmissionOffTheSteps {
        /// The program loop asked about.
        loop_: u32,
        /// The kernel step the emission names, in the record's own
        /// numbering: it has no written step.
        step: usize,
        /// How many steps the record holds for the loop.
        steps: usize,
    },
    /// A segment the step owns lies past the end of the loop — the
    /// replay record and the canonical record disagree about how long
    /// the chain is.
    SpanOffTheLoop {
        /// The step asked about.
        step: u32,
        /// One past the segment the step claims.
        end: usize,
        /// How many segments the loop has.
        segments: usize,
    },
}

impl core::fmt::Display for StepSegmentsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoSuchLoop { loops } => {
                write!(f, "the program has {loops} loops")
            }
            Self::NoSuchStep { steps } => {
                write!(f, "the loop's program has {steps} steps")
            }
            Self::NoRecord { loop_ } => {
                write!(f, "the structure record does not describe loop {loop_}")
            }
            Self::RecordShape {
                loop_,
                authored,
                recorded,
            } => write!(
                f,
                concat!(
                    "loop {} authors {} steps and its structure record ",
                    "describes {}, so the two are not about the same program"
                ),
                loop_, authored, recorded
            ),
            Self::LoopOrder { loop_index } => write!(
                f,
                concat!(
                    "the structure record puts loop {} inside loops that do not nest, ",
                    "so it orders no loops and nothing says which refs its entities ",
                    "were named with"
                ),
                loop_index
            ),
            // `StepArg::label()` already says the word "radius" where
            // the role has one ("radius", "carrier radius", "arrival
            // carrier radius"), so the sentence names the argument and
            // does not say it twice.
            Self::RadiusNotAnArgument { step, arg } => write!(
                f,
                concat!(
                    "the record says step {}'s {} drew a segment, and that step ",
                    "holds no such argument"
                ),
                step,
                arg.label()
            ),
            Self::EmissionOffTheLoop {
                step,
                arg,
                segment,
                segments,
            } => write!(
                f,
                concat!(
                    "the record says step {}'s {} drew segment {} on a loop with ",
                    "{} of them"
                ),
                step,
                arg.label(),
                segment,
                segments
            ),
            Self::CarrierRecordsEmissions { loop_, emissions } => write!(
                f,
                concat!(
                    "loop {} is a carrier form, whose one radius is the whole ",
                    "boundary's and draws no segment of its own, and its record ",
                    "carries {} radius emissions"
                ),
                loop_, emissions
            ),
            Self::EmissionOffTheSteps { loop_, step, steps } => write!(
                f,
                "the record says step {step} of loop {loop_} drew a radius, and it records \
                 {steps} steps for that loop"
            ),
            Self::SpanOffTheLoop {
                step,
                end,
                segments,
            } => write!(
                f,
                "step {step} claims segments up to {end} on a loop with {segments} of them"
            ),
        }
    }
}

impl core::error::Error for StepSegmentsError {}

// ------------------------------------------------------------------
// Slot access
// ------------------------------------------------------------------

/// **The one home for narrowing a program address from a `usize`** —
/// a step's index in a recording, the index of the loop it sits in, or
/// a segment it produced — to the `u32` [`crate::SlotId::Profile`],
/// [`ProgramRefusal`] and [`crate::eval::CanonicalSegment`] carry it as.
///
/// D2 addendum row 4. Every caller of this holds the collection the
/// index came from, so an index past `u32` would be 2^32 elements in
/// memory at once: a typed refusal here would guard a state the
/// machine excludes, unlike [`RecordedProgramError::SubdivisionCount`],
/// whose count is one number a caller writes and whose refusal is
/// therefore real. Stated once, here, so no site has to restate it.
///
/// # Panics
///
/// Never, for the reason above; the `unreachable!` is the fail-loud
/// spelling of "the machine got there anyway".
pub(crate) fn program_index(i: usize) -> u32 {
    let Ok(narrowed) = u32::try_from(i) else {
        unreachable!("a collection of {i} elements does not fit in memory")
    };
    narrowed
}

/// The role of an arc spec's carrier radius — `CarrierRadius`, or its
/// arrival twin. Named apart because two readers need the pairing: the
/// role table's `Radius`, `Sweep` and `ArcLen` rows, and
/// [`radius_arg_of`], which maps `profile`'s radius vocabulary onto it.
fn carrier_radius_role(second: bool) -> StepArg {
    StepArg::CarrierRadius.of_spec(second)
}

/// The role of a fillet's own radius, on every fillet-bearing step —
/// read by the role table and by [`radius_arg_of`].
const FILLET_RADIUS_ROLE: StepArg = StepArg::Radius;

/// **One argument of a step**, in the role table's terms
/// (`loop_roles!`): a number, or a point, which is one read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgRow<N, R> {
    /// A number, at its role.
    Number(StepArg, N),
    /// A point, at its role.
    Point(PointArg, R),
}

/// The role-table rows a target contributes: a point target's point, a
/// lone coordinate's number, none for `Start`.
///
/// Exhaustive on the target vocabulary rather than a test for one
/// form: a target form that carries expressions and pairs no role is
/// an expression no slot addresses, and resolution fails loudly on it
/// ([`Leaf`]).
macro_rules! target_roles {
    ($target:expr, $second:expr, $out:expr) => {{
        let second: bool = $second;
        match $target {
            ProgramTarget::Point(p) => {
                let at = PointArg::Target.of_spec(second);
                $out.push(ArgRow::Point(at, p));
            }
            ProgramTarget::AtX(x) => {
                let at = PointArg::Target.of_spec(second).x();
                $out.push(ArgRow::Number(at, x));
            }
            ProgramTarget::AtY(y) => {
                let at = PointArg::Target.of_spec(second).y();
                $out.push(ArgRow::Number(at, y));
            }
            ProgramTarget::Start | ProgramTarget::StartArriving | ProgramTarget::OnTrace { .. } => {
            }
        }
    }};
}

/// The role-table rows of a direction: the roles of the director of the
/// same form.
macro_rules! direction_roles {
    ($dir:expr, $out:expr) => {{
        match $dir {
            ProgramDirection::Angle(e) => $out.push(ArgRow::Number(StepArg::AngleVal, e)),
            ProgramDirection::Toward { dx, dy } => {
                $out.push(ArgRow::Number(StepArg::DirX, dx));
                $out.push(ArgRow::Number(StepArg::DirY, dy));
            }
        }
    }};
}

/// The role-table rows of one arc spec; `second` selects the arrival
/// twins ([`StepArg::other_spec`]).
macro_rules! spec_roles {
    ($spec:expr, $second:expr, $out:expr) => {{
        use ProgramArcData as S;
        use StepArg as A;
        let second: bool = $second;
        match $spec {
            S::Radius { r, .. } => $out.push(ArgRow::Number(carrier_radius_role(second), r)),
            S::Bulge { target, b } => {
                target_roles!(target, second, $out);
                $out.push(ArgRow::Number(A::Bulge.of_spec(second), b));
            }
            S::Via { q, target } => {
                $out.push(ArgRow::Point(PointArg::Via.of_spec(second), q));
                target_roles!(target, second, $out);
            }
            S::Center { c, target, .. } => {
                let at = PointArg::Center.of_spec(second);
                $out.push(ArgRow::Point(at, c));
                target_roles!(target, second, $out);
            }
            S::Sweep { r, angle, .. } => {
                $out.push(ArgRow::Number(carrier_radius_role(second), r));
                $out.push(ArgRow::Number(A::SweepVal.of_spec(second), angle));
            }
            S::ArcLen { r, len, .. } => {
                $out.push(ArgRow::Number(carrier_radius_role(second), r));
                $out.push(ArgRow::Number(A::ArcLenVal.of_spec(second), len));
            }
            S::End { target } => target_roles!(target, second, $out),
        }
    }};
}

/// The role-table rows of one chain step, in the step's own field
/// order.
macro_rules! step_roles {
    ($step:expr, $out:expr) => {{
        use ProgramStep as P;
        use StepArg as A;
        match $step {
            P::Start(p) | P::At(p) | P::FarEndTo(p) => $out.push(ArgRow::Point(PointArg::Point, p)),
            P::Angle(e) => $out.push(ArgRow::Number(A::AngleVal, e)),
            P::Toward { dx, dy } => {
                $out.push(ArgRow::Number(A::DirX, dx));
                $out.push(ArgRow::Number(A::DirY, dy));
            }
            P::Tangent | P::Cusp | P::CloseTo | P::AlongTrace { .. } => {}
            P::Turn(e) => $out.push(ArgRow::Number(A::TurnVal, e)),
            P::Line(e) => $out.push(ArgRow::Number(A::Length, e)),
            P::LineTo(t) => target_roles!(t, false, $out),
            P::ArcOnto(t) => match t {
                ProgramDirectedTarget::Point { p, dir } => {
                    $out.push(ArgRow::Point(PointArg::Target, p));
                    direction_roles!(dir, $out);
                }
                ProgramDirectedTarget::Start { dir } => direction_roles!(dir, $out),
                ProgramDirectedTarget::StartArriving => {}
            },
            P::ArcTo(spec) => spec_roles!(spec, false, $out),
            P::EllipseTo {
                c,
                along: [dx, dy],
                factor,
                target,
                ..
            } => {
                $out.push(ArgRow::Point(PointArg::Center, c));
                $out.push(ArgRow::Number(A::DirX, dx));
                $out.push(ArgRow::Number(A::DirY, dy));
                $out.push(ArgRow::Number(A::Stretch, factor));
                target_roles!(target, false, $out);
            }
            P::Fillet(radius) => $out.push(ArgRow::Number(FILLET_RADIUS_ROLE, radius)),
            P::FilletArc { radius, spec } => {
                $out.push(ArgRow::Number(FILLET_RADIUS_ROLE, radius));
                spec_roles!(spec, true, $out);
            }
            P::ArcFillet { spec, radius } => {
                spec_roles!(spec, false, $out);
                $out.push(ArgRow::Number(FILLET_RADIUS_ROLE, radius));
            }
            P::ArcFilletArc {
                spec,
                radius,
                spec2,
            } => {
                spec_roles!(spec, false, $out);
                $out.push(ArgRow::Number(FILLET_RADIUS_ROLE, radius));
                spec_roles!(spec2, true, $out);
            }
        }
    }};
}

/// **THE role table of a loop program: which role ([`ArgRow`]) each
/// argument of each authored step carries, keyed by step, in
/// enumeration order** — step order, then each step's own field order,
/// deterministic and pinned by tests.
///
/// The one declaration the three consumers of a role read:
/// - the enumeration ([`LoopProgram::step_args`], [`LoopEntry::step_radii`])
///   reads the roles in order;
/// - the addressing (`SlotPayload::args`, and the recorded program's
///   notation) finds the row whose `(step, role)` is asked for;
/// - the resolution ([`res_chain_step`], and [`LoopProgram::resolve`]'s
///   carrier arms) tags a refusal with the role this table pairs with
///   the very argument that refused ([`Leaf`]).
///
/// So a refusal reports at a slot the census enumerates, and that slot
/// addresses the expression that refused, by construction. A macro
/// rather than a function because it is borrow-generic
/// ([`row_readers`]). A carrier form authors one step, numbered 0.
/// The table holds no other value's table, so it has no use for the
/// reader's name.
macro_rules! loop_roles {
    ($loop:expr, $_reader:ident, $out:expr) => {{
        use StepArg as A;
        let carrier = match $loop {
            LoopProgram::Chain(steps) => {
                for (i, s) in steps.into_iter().enumerate() {
                    chain_step_rows!(s, program_index(i), $out);
                }
                None
            }
            LoopProgram::Circle { centre, radius } => Some((centre, radius, None)),
            LoopProgram::CircleSplit {
                centre,
                radius,
                phase,
                ..
            } => Some((centre, radius, Some(phase))),
            LoopProgram::Ellipse {
                centre,
                along: [dx, dy],
                a,
                b,
            } => {
                $out.push((0, ArgRow::Point(PointArg::Center, centre)));
                $out.push((0, ArgRow::Number(A::DirX, dx)));
                $out.push((0, ArgRow::Number(A::DirY, dy)));
                $out.push((0, ArgRow::Number(A::SemiAlong, a)));
                $out.push((0, ArgRow::Number(A::SemiAcross, b)));
                None
            }
            LoopProgram::Rectangle {
                centre,
                width,
                height,
            } => {
                $out.push((0, ArgRow::Point(PointArg::Center, centre)));
                $out.push((0, ArgRow::Number(A::Width, width)));
                $out.push((0, ArgRow::Number(A::Height, height)));
                None
            }
        };
        if let Some((centre, radius, phase)) = carrier {
            $out.push((0, ArgRow::Point(PointArg::Center, centre)));
            $out.push((0, ArgRow::Number(A::Radius, radius)));
            if let Some(phase) = phase {
                $out.push((0, ArgRow::Number(A::Phase, phase)));
            }
        }
    }};
}

/// **The role table of a profile's entry** ([`LoopEntry`]): a drawn
/// loop's is its program's (`loop_roles!`); a block's is its index's
/// row, then its body's at its body's addresses; a face's loop holds no
/// argument of a step.
macro_rules! entry_roles {
    ($entry:expr, $reader:ident, $out:expr) => {{
        match $entry {
            LoopEntry::Drawn(drawn) => $out.extend(drawn.$reader()),
            LoopEntry::Each { index, body } => {
                $out.push((0, ArgRow::Number(StepArg::Index, index)));
                $out.extend(body.$reader());
            }
            LoopEntry::OfFace(_) => {}
        }
    }};
}

/// One chain step's rows of `loop_roles!`: `step_roles!` keyed by
/// the step's authored index.
macro_rules! chain_step_rows {
    ($s:expr, $step:expr, $out:expr) => {{
        let step: u32 = $step;
        let mut roles = Vec::new();
        step_roles!($s, roles);
        $out.extend(roles.into_iter().map(|row| (step, row)));
    }};
}

/// The arguments of one loop of a stored program, each with its step.
type StoredArgs<'a> = Vec<(u32, ArgRow<&'a VarId, &'a VarId>)>;

/// Authored step `step`'s rows of `loop_roles!`, shared — the rows
/// [`res_chain_step`] resolves a chain step through, built without the
/// rest of its loop.
fn step_rows(s: &ProgramStep, step: u32) -> StoredArgs<'_> {
    let mut out = Vec::new();
    chain_step_rows!(s, step, out);
    out
}

/// **The document-layer argument role a profile-side radius role
/// names.**
///
/// `profile` records WHICH of a step's radius arguments drew an arc in
/// its own vocabulary — it has no name for a document slot — and this
/// maps it onto the role table's own radius roles
/// ([`carrier_radius_role`], [`FILLET_RADIUS_ROLE`]), so the pairing is
/// not restated here.
fn radius_arg_of(role: profile::RadiusRole) -> StepArg {
    match role {
        profile::RadiusRole::Fillet => FILLET_RADIUS_ROLE,
        profile::RadiusRole::Carrier => carrier_radius_role(false),
        profile::RadiusRole::Carrier2 => carrier_radius_role(true),
    }
}

impl LoopEntry {
    /// **This loop re-authored**: every argument a formula reading its
    /// variable, at the dimension its role reads it at.
    #[must_use]
    pub fn authored(&self) -> LoopEntry<crate::Formula> {
        self.authored_with(&mut crate::Formula::var, &mut crate::Operand::Var)
    }

    /// [`Self::authored`], each number written by `reader` and each point
    /// by `operand`.
    pub(crate) fn authored_with(
        &self,
        reader: &mut dyn FnMut(VarId, Dimension) -> crate::Formula,
        operand: &mut dyn FnMut(VarId) -> crate::Operand,
    ) -> LoopEntry<crate::Formula> {
        let dims: std::collections::BTreeMap<VarId, Dimension> = self
            .rows()
            .into_iter()
            .map(|((_, arg), &var)| (var, arg.dimension()))
            .collect();
        let Ok(authored) = self.try_map_slots(
            // Neither writer is told where an argument is.
            0,
            &mut |var| {
                let Some(&dim) = dims.get(var) else {
                    unreachable!("a loop's slot walk and its roles list the same arguments")
                };
                Ok::<_, core::convert::Infallible>(reader(*var, dim))
            },
            &mut |_, &var| Ok(operand(var)),
        );
        authored
    }

    /// **Whether a step of this entry reads a trace**
    /// ([`ProfileProgram::reads_a_face`]).
    #[must_use]
    pub fn reads_a_trace(&self) -> bool {
        match self {
            Self::Drawn(drawn) => drawn.reads_a_trace(),
            Self::Each { body, .. } => body.reads_a_trace(),
            Self::OfFace(_) => false,
        }
    }

    /// **Whether a step of this entry lowers against the pen**
    /// ([`ProfileProgram::resolves_in_an_evaluation`]).
    #[must_use]
    pub fn runs_from_the_pen(&self) -> bool {
        match self {
            Self::Drawn(drawn) => drawn.runs_from_the_pen(),
            Self::Each { body, .. } => body.runs_from_the_pen(),
            Self::OfFace(_) => false,
        }
    }

    /// [`LoopProgram::writes_a_chain`] of the entry's loop.
    fn writes_a_chain(&self) -> bool {
        match self {
            Self::Drawn(drawn) => drawn.writes_a_chain(),
            Self::Each { body, .. } => body.writes_a_chain(),
            Self::OfFace(_) => false,
        }
    }

    /// [`LoopProgram::chain_steps`] of the entry's loop.
    fn chain_steps(&self) -> &[ProgramStep] {
        match self {
            Self::Drawn(drawn) => drawn.chain_steps(),
            Self::Each { body, .. } => body.chain_steps(),
            Self::OfFace(_) => &[],
        }
    }

    /// **This entry as far as it resolves at `env`**: a drawn loop's
    /// [`LoopProgram::resolved_short`]; nothing for a block, which lists
    /// no members here, nor for a face's loop, which no body is here to
    /// say.
    fn resolved_short(&self, env: &VarEnv<f64>, loop_: u32) -> LoopShort {
        match self {
            Self::Drawn(drawn) => drawn.resolved_short(env, loop_),
            Self::Each { .. } | Self::OfFace(_) => LoopShort {
                steps: Vec::new(),
                anchor: None,
            },
        }
    }
}

/// **The numbers among a loop's arguments `args`**, each at its role:
/// every [`ArgRow::Number`], and the coordinates of every point written in
/// place ([`crate::expr::Slot::read_numbers`]), which an authored loop has
/// and a stored one does not: its points are variables.
fn number_rows<'a, S: crate::expr::Slot>(
    args: Vec<(u32, ArgRow<&'a S, &'a S::Read>)>,
) -> Vec<((u32, StepArg), &'a S)> {
    let mut out = Vec::new();
    for (step, row) in args {
        match row {
            ArgRow::Number(arg, e) => out.push(((step, arg), e)),
            ArgRow::Point(point, read) => {
                out.extend(coordinate_rows(step, point, S::read_numbers(read)));
            }
        }
    }
    out
}

/// [`number_rows`], exclusive.
fn number_rows_mut<'a, S: crate::expr::Slot>(
    args: Vec<(u32, ArgRow<&'a mut S, &'a mut S::Read>)>,
) -> Vec<((u32, StepArg), &'a mut S)> {
    let mut out = Vec::new();
    for (step, row) in args {
        match row {
            ArgRow::Number(arg, e) => out.push(((step, arg), e)),
            ArgRow::Point(point, read) => {
                out.extend(coordinate_rows(step, point, S::read_numbers_mut(read)));
            }
        }
    }
    out
}

impl<S: crate::expr::Slot> LoopProgram<S> {
    /// **This loop's arguments**, each with its step, in the role
    /// table's order (`loop_roles!`).
    pub(crate) fn args(&self) -> Vec<(u32, ArgRow<&S, &S::Read>)> {
        let mut out = Vec::new();
        loop_roles!(self, args, out);
        out
    }

    /// [`Self::args`], exclusive.
    pub(crate) fn args_mut(&mut self) -> Vec<(u32, ArgRow<&mut S, &mut S::Read>)> {
        let mut out = Vec::new();
        loop_roles!(self, args_mut, out);
        out
    }

    /// **The numbers this loop holds**, each at its role
    /// ([`number_rows`]).
    fn rows(&self) -> Vec<((u32, StepArg), &S)> {
        number_rows::<S>(self.args())
    }

    /// [`Self::rows`], exclusive.
    fn rows_mut(&mut self) -> Vec<((u32, StepArg), &mut S)> {
        number_rows_mut::<S>(self.args_mut())
    }

    /// **Whether this loop is written as one circle**: a `circle_split`
    /// in two draws the same two arcs, and they are its author's.
    fn draws_a_circle(&self) -> bool {
        match self {
            LoopProgram::Circle { .. } => true,
            LoopProgram::Chain(_)
            | LoopProgram::CircleSplit { .. }
            | LoopProgram::Ellipse { .. }
            | LoopProgram::Rectangle { .. } => false,
        }
    }

    /// **How many authored steps this loop has** — the length of the
    /// step axis of `SlotId::Profile { loop_, step, .. }`.
    ///
    /// A carrier form authors ONE step, numbered 0: that is the step
    /// the slot vocabulary addresses its centre and radius at, and the
    /// step the replay's record describes.
    #[must_use]
    pub fn authored_steps(&self) -> usize {
        match self {
            LoopProgram::Chain(steps) => steps.len(),
            LoopProgram::Circle { .. }
            | LoopProgram::CircleSplit { .. }
            | LoopProgram::Ellipse { .. }
            | LoopProgram::Rectangle { .. } => 1,
        }
    }

    /// **The one radius every edge of this loop is drawn at**, where
    /// the loop is a CARRIER form and has one.
    ///
    /// The carrier forms — `circle(centre, r)` and
    /// `circle_split(centre, r, n, phase)` — are the loops whose whole
    /// boundary is a single arc carrier: every segment they replay to
    /// is an arc of that one radius, whatever the subdivision. So the
    /// answer is per LOOP and needs no per-segment address, and a
    /// consumer that has a canonical loop index has everything it
    /// needs.
    ///
    /// A CHAIN loop answers `None`, and that is a scope statement, not
    /// an omission: a chain's arc steps carry their own radii, each
    /// addressing its own segments, so there is no per-loop answer to
    /// give. [`LoopProgram::step_radii`] is the per-STEP question and
    /// [`ProfileProgram::segment_radii`] the per-EDGE one; both answer
    /// for a carrier form too, so a caller that wants one rule for
    /// both shapes asks them rather than this.
    ///
    /// The address is the loop's `Radius` slot
    /// (`SlotId::Profile { loop_, step: 0, arg: StepArg::Radius }`);
    /// this hands back the expression that slot holds, which is what a
    /// lowering needs to lower. Whether it answers is also the one test
    /// of whether a loop's pieces are arcs of one carrier, which the
    /// coincidence door reads to name a swept wall's pieces as one.
    fn carrier_radius(&self) -> Option<&S> {
        match self {
            LoopProgram::Circle { radius, .. } | LoopProgram::CircleSplit { radius, .. } => {
                Some(radius)
            }
            LoopProgram::Chain(_) | LoopProgram::Ellipse { .. } | LoopProgram::Rectangle { .. } => {
                None
            }
        }
    }

    /// **Every radius expression this loop authors**, in program-step
    /// order and, within a step, in its own slot-enumeration order —
    /// the per-STEP question [`LoopProgram::carrier_radius`] is the
    /// per-LOOP one.
    ///
    /// A CARRIER form answers its one radius at step 0, the step that
    /// replays to the whole loop, so one entry here means one radius
    /// on every edge. A CHAIN answers one entry per radius-bearing
    /// ARGUMENT ([`StepArg::is_radius`]) — an `arc_to` in a
    /// radius-carrying mode, a `fillet`, and each of a fused step's
    /// two or three; a straight step holds none and answers nothing.
    /// A step appears as many times as it holds radii, because the
    /// question is which spellings this program authors and a fused
    /// step authors several.
    ///
    /// **This is the PROGRAM-side question and nothing else asks it.**
    /// It reads no record, so it cannot say which segment a radius
    /// draws — that is [`ProfileProgram::segment_radii`], which reads
    /// the replay's emission record and answers only where that record
    /// says an arc was drawn. Its answer is a SUBSET of this one: a
    /// radius that drew a segment is a radius the program authors, and
    /// enumerating every argument here is what makes that true by
    /// construction rather than by a rule the two doors share. The
    /// direction of the inclusion is the invariant the memo's
    /// stale-token guard rests on: the content key feeds this answer,
    /// the attach stamps that one, and a spelling that reaches a wall
    /// has therefore always reached the key.
    #[must_use]
    pub fn step_radii(&self) -> Vec<(u32, &S)> {
        self.rows()
            .into_iter()
            .filter(|((_, arg), _)| arg.is_radius())
            .map(|((step, _), expr)| (step, expr))
            .collect()
    }

    /// This loop's argument roles per step, deterministic order — every
    /// address this program holds an expression at, and nothing else.
    ///
    /// The enumerator the slot walk already ran on, made public so a
    /// caller asking "which arguments does this program have?" — a
    /// notation being checked, a suite covering every role — asks the
    /// program rather than re-deriving the answer from the verb table.
    #[must_use]
    pub fn step_args(&self) -> Vec<(u32, StepArg)> {
        self.rows()
            .into_iter()
            .map(|(address, _)| address)
            .collect()
    }
}

impl<S: crate::expr::Slot> LoopEntry<S> {
    /// **This entry's arguments**, each with its step, in the role
    /// table's order ([`entry_roles`]).
    pub(crate) fn args(&self) -> Vec<(u32, ArgRow<&S, &S::Read>)> {
        let mut out = Vec::new();
        entry_roles!(self, args, out);
        out
    }

    /// [`Self::args`], exclusive.
    pub(crate) fn args_mut(&mut self) -> Vec<(u32, ArgRow<&mut S, &mut S::Read>)> {
        let mut out = Vec::new();
        entry_roles!(self, args_mut, out);
        out
    }

    /// **The numbers this entry holds**, each at its role
    /// ([`number_rows`]).
    pub(crate) fn rows(&self) -> Vec<((u32, StepArg), &S)> {
        number_rows::<S>(self.args())
    }

    /// [`Self::rows`], exclusive.
    pub(crate) fn rows_mut(&mut self) -> Vec<((u32, StepArg), &mut S)> {
        number_rows_mut::<S>(self.args_mut())
    }

    /// **This entry as a block** ([`LoopEntry::Each`]): the index it
    /// repeats over and the loop it repeats; `None` for any other. For a
    /// reader that wants the index: one that does something else for each
    /// kind of entry matches on the entry.
    #[must_use]
    pub fn block(&self) -> Option<(&S, &LoopProgram<S>)> {
        match self {
            Self::Drawn(_) | Self::OfFace(_) => None,
            Self::Each { index, body } => Some((index, body)),
        }
    }

    /// **The loop of the face** this entry holds, where it holds one
    /// ([`LoopEntry::OfFace`]).
    #[must_use]
    pub fn of_face(&self) -> Option<&FaceLoop<S::Read>> {
        match self {
            Self::Drawn(_) | Self::Each { .. } => None,
            Self::OfFace(of) => Some(of),
        }
    }

    /// **Whether the entry's loop is written as one circle**. A face's loop
    /// is not, whatever the face has.
    #[must_use]
    pub fn draws_a_circle(&self) -> bool {
        match self {
            Self::Drawn(drawn) => drawn.draws_a_circle(),
            Self::Each { body, .. } => body.draws_a_circle(),
            Self::OfFace(_) => false,
        }
    }

    /// **How many steps the entry writes** ([`LoopProgram::authored_steps`]):
    /// one for a face's loop, whose author wrote one thing.
    #[must_use]
    pub fn authored_steps(&self) -> usize {
        match self {
            Self::Drawn(drawn) => drawn.authored_steps(),
            Self::Each { body, .. } => body.authored_steps(),
            Self::OfFace(_) => 1,
        }
    }

    /// **The one radius the whole loop is drawn at**, for a loop whose
    /// pieces are arcs of one circle.
    #[must_use]
    pub fn carrier_radius(&self) -> Option<&S> {
        match self {
            Self::Drawn(drawn) => drawn.carrier_radius(),
            Self::Each { body, .. } => body.carrier_radius(),
            Self::OfFace(_) => None,
        }
    }

    /// **Every radius the entry authors** ([`LoopProgram::step_radii`]).
    #[must_use]
    pub fn step_radii(&self) -> Vec<(u32, &S)> {
        match self {
            Self::Drawn(drawn) => drawn.step_radii(),
            Self::Each { body, .. } => body.step_radii(),
            Self::OfFace(_) => Vec::new(),
        }
    }

    /// **The entry's steps, values erased** ([`LoopProgram::shape`]): none
    /// for a face's loop, whose one step has no verb.
    #[must_use]
    pub fn shape(&self) -> Vec<crate::StepShape> {
        match self {
            LoopEntry::Drawn(drawn) => drawn.shape(),
            LoopEntry::Each { body, .. } => body.shape(),
            LoopEntry::OfFace(_) => Vec::new(),
        }
    }

    /// **The reads this entry holds**, each at its seat as entry `loop_`
    /// of a program: its steps' points, or a hole's edge.
    fn read_rows(&self, loop_: usize) -> Vec<(crate::OperandSlot, &S::Read)> {
        let hole = self.of_face().and_then(FaceLoop::read);
        let points = self.args().into_iter();
        (hole.into_iter().map(|edge| (hole_seat(loop_), edge)))
            .chain(points.filter_map(|(step, row)| point_row(loop_, step, row)))
            .collect()
    }

    /// [`Self::read_rows`], exclusive.
    fn read_rows_mut(&mut self, loop_: usize) -> Vec<(crate::OperandSlot, &mut S::Read)> {
        match self {
            Self::OfFace(of) => {
                let hole = of.read_mut().into_iter();
                hole.map(|edge| (hole_seat(loop_), edge)).collect()
            }
            Self::Drawn(_) | Self::Each { .. } => (self.args_mut().into_iter())
                .filter_map(|(step, row)| point_row(loop_, step, row))
                .collect(),
        }
    }

    /// **This entry in another slot form**, as entry `loop_` of a program:
    /// a block's index first, and each read (a step's point, a hole's
    /// edge) through `read`, handed its seat.
    ///
    /// # Errors
    ///
    /// `f`'s or `read`'s first.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        loop_: usize,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<LoopEntry<S2>, E> {
        let at = program_index(loop_);
        let mut point = |step, arg, held: &S::Read| {
            read(
                crate::OperandSlot::Point {
                    loop_: at,
                    step,
                    arg,
                },
                held,
            )
        };
        Ok(match self {
            LoopEntry::Drawn(drawn) => LoopEntry::Drawn(drawn.try_map_slots(f, &mut point)?),
            LoopEntry::Each { index, body } => LoopEntry::Each {
                index: f(index)?,
                body: body.try_map_slots(f, &mut point)?,
            },
            LoopEntry::OfFace(of) => {
                LoopEntry::OfFace(of.try_map(|edge| read(hole_seat(loop_), edge))?)
            }
        })
    }
}

// ------------------------------------------------------------------
// Resolution (the C6 lane, plus the lift's second pass)
//
// Resolution itself is scalar-generic: an expression evaluates at
// whatever scalar its environment binds. What is C6-pinned is not the
// arithmetic but the STRUCTURE the resolved values then feed — which
// is why the second pass resolves at `T` and replays GUIDED, rather
// than replaying freely at `T`.
// ------------------------------------------------------------------

/// **The resolver's leaf**: evaluates one argument of a loop at the
/// resolution scalar, tagging a refusal with the address the role table
/// pairs with that argument in `args`.
///
/// Every resolver below reaches the evaluator through this and names
/// no role of its own, so the role a refusal reports is the role the
/// enumeration lists and the addressing answers for. The argument's own
/// address is the one link between a named field and its row that neither
/// side has to restate, and the role is looked up before the evaluation
/// rather than on refusal, so an argument the table omits fails loudly on
/// every resolution of its step shape.
///
/// Made only by [`res_chain_step`] and [`LoopProgram::resolve`]'s
/// carrier arms, which build `args` from the same binding they then
/// resolve.
struct Leaf<'r, T> {
    args: StoredArgs<'r>,
    env: &'r VarEnv<T>,
    loop_: u32,
}

impl<T: Decide> Leaf<'_, T> {
    /// The number `e`.
    fn number(&self, e: &VarId) -> Result<T, (SlotId, EvalError)> {
        let Some((step, arg)) = self.args.iter().find_map(|&(step, row)| match row {
            ArgRow::Number(arg, there) if std::ptr::eq(there, e) => Some((step, arg)),
            _ => None,
        }) else {
            unreachable!("the role table pairs no role with a number the resolver reads")
        };
        self.at(step, arg, *e)
    }

    /// The variable `var` read as the number `arg` of `step`.
    fn at(&self, step: u32, arg: StepArg, var: VarId) -> Result<T, (SlotId, EvalError)> {
        let loop_ = self.loop_;
        eval_var::<T>(var, arg.dimension(), self.env)
            .map_err(|source| (SlotId::Profile { loop_, step, arg }, source))
    }

    /// The point `p`.
    fn point(&self, p: &VarId) -> Result<Point2<T>, (SlotId, EvalError)> {
        let Some((step, arg)) = self.args.iter().find_map(|&(step, row)| match row {
            ArgRow::Point(arg, there) if std::ptr::eq(there, p) => Some((step, arg)),
            _ => None,
        }) else {
            unreachable!("the role table pairs no role with a point the resolver reads")
        };
        res_point(*p, self.env, self.loop_, step, arg)
    }
}

/// **The point `var` that step `step` of loop `loop_` reads as `arg`**:
/// each coordinate its definition writes ([`VarEnv::points`]), a refusal
/// at the coordinate's address.
///
/// # Errors
///
/// The refusing coordinate's address and refusal, or the point's own
/// ([`crate::OperandSlot::Point`]) where the environment holds no such
/// point: a deleted one.
pub(crate) fn res_point<T: Decide>(
    var: VarId,
    env: &VarEnv<T>,
    loop_: u32,
    step: u32,
    arg: PointArg,
) -> Result<Point2<T>, (SlotId, EvalError)> {
    let Some(&[x, y]) = env.points.get(&var) else {
        let seat = crate::OperandSlot::Point { loop_, step, arg };
        return Err((SlotId::Operand(seat), EvalError::UnresolvedVar { var }));
    };
    let coordinate = |along: StepArg, var| {
        eval_var::<T>(var, along.dimension(), env).map_err(|source| {
            let slot = SlotId::Profile {
                loop_,
                step,
                arg: along,
            };
            (slot, source)
        })
    };
    Ok(Point2::new(
        coordinate(arg.x(), x)?,
        coordinate(arg.y(), y)?,
    ))
}

/// Resolves chain step `s`, authored step `step` of loop `loop_`,
/// through a leaf built from `s`'s OWN rows — the one entry to
/// [`res_step`], so the rows and the expressions they are looked up
/// against are one borrow.
pub(crate) fn res_chain_step<T: Decide>(
    s: &ProgramStep,
    env: &VarEnv<T>,
    loop_: u32,
    step: u32,
) -> Result<Step<T>, (SlotId, EvalError)> {
    let args = step_rows(s, step);
    res_step(s, &Leaf { args, env, loop_ })
}

/// Resolves a target's expressions through `res`, which addresses a
/// point target's coordinates at the roles `loop_roles!` gives them —
/// the `Target2*` twins on a fused step's second spec.
///
/// This is the target vocabulary's ONE construct hop: every target a
/// document program carries — a straight leg's, a continuation's, a
/// tangent arc's, and the endpoint inside every endpoint-bearing arc
/// mode — resolves here, so the form set is matched in exactly one
/// place below the document type's own declaration and the role
/// table's. The direction the compiler cannot check is the one this
/// function runs in: it MATCHES [`ProgramTarget`] and CONSTRUCTS a
/// [`profile::Target`], so a form the kernel vocabulary gains is
/// invisible here. The census keyed on `profile::TargetKind::ALL`
/// (`tests/switch_program_vocabulary.rs`) is what sees it, and it
/// checks the other half of the same arm too: that each form resolves
/// to ITS OWN form rather than being laundered into a neighbour's.
fn res_target<T: Decide>(
    t: &ProgramTarget,
    res: &Leaf<'_, T>,
) -> Result<profile::Target<T>, (SlotId, EvalError)> {
    Ok(match t {
        ProgramTarget::Start => profile::Target::Start,
        ProgramTarget::StartArriving => profile::Target::StartArriving,
        ProgramTarget::Point(p) => profile::Target::Point(res.point(p)?),
        ProgramTarget::OnTrace { .. } | ProgramTarget::AtX(_) | ProgramTarget::AtY(_) => {
            unreachable!(
                "a step found from the pen resolves through `crate::trace`, and `line_to` a \
                 coordinate is a step of its own"
            )
        }
    })
}

/// Resolves a direction to its scalar-valued mirror, in the form it was
/// written.
fn res_direction<T: Decide>(
    dir: &ProgramDirection,
    res: &Leaf<'_, T>,
) -> Result<profile::Direction<T>, (SlotId, EvalError)> {
    Ok(match dir {
        ProgramDirection::Angle(e) => profile::Direction::Angle(res.number(e)?),
        ProgramDirection::Toward { dx, dy } => profile::Direction::Toward {
            dx: res.number(dx)?,
            dy: res.number(dy)?,
        },
    })
}

/// Resolves an `arc_onto`'s target to its scalar-valued mirror.
fn res_directed_target<T: Decide>(
    t: &ProgramDirectedTarget,
    res: &Leaf<'_, T>,
) -> Result<profile::DirectedTarget<T>, (SlotId, EvalError)> {
    Ok(match t {
        ProgramDirectedTarget::Point { p, dir } => profile::DirectedTarget::Point {
            p: res.point(p)?,
            dir: res_direction(dir, res)?,
        },
        ProgramDirectedTarget::Start { dir } => profile::DirectedTarget::Start {
            dir: res_direction(dir, res)?,
        },
        ProgramDirectedTarget::StartArriving => profile::DirectedTarget::StartArriving,
    })
}

/// Resolves one chain step to its scalar-valued mirror.
///
/// This is the direction the compiler cannot check: it MATCHES
/// [`ProgramStep`] and CONSTRUCTS a [`Step`], so a verb `profile`'s
/// table gains is invisible here. The census in
/// `tests/switch_program_vocabulary.rs` is what sees it.
fn res_step<T: Decide>(s: &ProgramStep, res: &Leaf<'_, T>) -> Result<Step<T>, (SlotId, EvalError)> {
    Ok(match s {
        ProgramStep::Start(p) => Step::Start(res.point(p)?),
        ProgramStep::At(p) => Step::At(res.point(p)?),
        ProgramStep::Angle(e) => Step::Angle(res.number(e)?),
        ProgramStep::Toward { dx, dy } => Step::Toward {
            dx: res.number(dx)?,
            dy: res.number(dy)?,
        },
        ProgramStep::Tangent => Step::Tangent,
        ProgramStep::Cusp => Step::Cusp,
        ProgramStep::Turn(e) => Step::Turn(res.number(e)?),
        ProgramStep::Line(e) => Step::Line(res.number(e)?),
        ProgramStep::LineTo(ProgramTarget::AtX(x)) => Step::LineToCoordinate {
            axis: profile::CoordinateAxis::X,
            at: res.number(x)?,
        },
        ProgramStep::LineTo(ProgramTarget::AtY(y)) => Step::LineToCoordinate {
            axis: profile::CoordinateAxis::Y,
            at: res.number(y)?,
        },
        ProgramStep::LineTo(t) => Step::LineTo(res_target(t, res)?),
        ProgramStep::ArcTo(spec) => Step::ArcTo(res_spec(spec, res)?),
        ProgramStep::EllipseTo {
            c,
            along: [dx, dy],
            factor,
            winding,
            target,
        } => Step::EllipseTo {
            c: res.point(c)?,
            along: geom_core::Vec2::new(res.number(dx)?, res.number(dy)?),
            factor: res.number(factor)?,
            winding: *winding,
            target: res_target(target, res)?,
        },
        ProgramStep::ArcOnto(t) => Step::ArcOnto(res_directed_target(t, res)?),
        ProgramStep::Fillet(e) => Step::Fillet {
            radius: res.number(e)?,
        },
        ProgramStep::FilletArc { radius, spec } => Step::FilletArc {
            radius: res.number(radius)?,
            spec: res_spec(spec, res)?,
        },
        ProgramStep::ArcFillet { spec, radius } => Step::ArcFillet {
            spec: res_spec(spec, res)?,
            radius: res.number(radius)?,
        },
        ProgramStep::ArcFilletArc {
            spec,
            radius,
            spec2,
        } => Step::ArcFilletArc {
            spec: res_spec(spec, res)?,
            radius: res.number(radius)?,
            spec2: res_spec(spec2, res)?,
        },
        ProgramStep::FarEndTo(p) => Step::FarEndTo(res.point(p)?),
        ProgramStep::CloseTo => Step::CloseTo,
        ProgramStep::AlongTrace { .. } => {
            unreachable!("a step reading a trace resolves through `crate::trace`")
        }
    })
}

/// Resolves an arc spec to its scalar-valued mirror. Which of a fused
/// step's specs this is — and so whether its arguments carry the
/// arrival twins — is the role table's to know, not this function's.
///
/// This is the hop the compiler cannot check in the direction that
/// matters: it matches the document vocabulary and CONSTRUCTS the
/// kernel one, so it stays well-typed while the kernel vocabulary
/// grows past it. The mode census keyed on `profile::ArcMode::ALL`
/// (`tests/switch_program_vocabulary.rs`) is what stands there, and it
/// checks both directions of the same arm: that every kernel mode is
/// reachable from a document spec, and that each one resolves to ITS
/// OWN mode rather than being laundered into a neighbour's.
fn res_spec<T: Decide>(
    spec: &ProgramArcData,
    res: &Leaf<'_, T>,
) -> Result<profile::ArcData<T>, (SlotId, EvalError)> {
    Ok(match spec {
        ProgramArcData::Radius { r, side } => profile::ArcData::Radius {
            r: res.number(r)?,
            side: *side,
        },
        ProgramArcData::Bulge { target, b } => profile::ArcData::Bulge {
            target: res_target(target, res)?,
            b: res.number(b)?,
        },
        ProgramArcData::Via { q, target } => profile::ArcData::Via {
            q: res.point(q)?,
            target: res_target(target, res)?,
        },
        ProgramArcData::Center { c, winding, target } => profile::ArcData::Center {
            c: res.point(c)?,
            winding: *winding,
            target: res_target(target, res)?,
        },
        ProgramArcData::Sweep { r, side, angle } => profile::ArcData::Sweep {
            r: res.number(r)?,
            side: *side,
            angle: res.number(angle)?,
        },
        ProgramArcData::ArcLen { r, side, len } => profile::ArcData::ArcLen {
            r: res.number(r)?,
            side: *side,
            len: res.number(len)?,
        },
        ProgramArcData::End { target } => profile::ArcData::End {
            target: res_target(target, res)?,
        },
    })
}

/// **Why a program did not resolve**: an expression that does not
/// evaluate, or a step reading a trace that refuses.
#[derive(Debug, Clone, PartialEq)]
pub enum ProgramResolveFault {
    /// An expression failed to resolve.
    Expr {
        /// The failing slot.
        slot: SlotId,
        /// The evaluator's refusal, unaltered.
        source: EvalError,
    },
    /// A step reading a trace refused ([`crate::trace`]).
    Trace(crate::trace::TraceRefusal),
    /// A block ([`LoopEntry::Each`]) resolved with no document, which
    /// alone lists its members ([`resolve_loops`],
    /// [`ProfileProgram::resolve`]): a program's pieces at values are an
    /// evaluation's to read.
    Unlisted {
        /// The written loop the block is.
        loop_: u32,
        /// Its index.
        index: VarId,
    },
    /// A block's members could not be listed: its index's count did
    /// not evaluate, or evaluated outside the counts an index holds.
    Members {
        /// The written loop the block is.
        loop_: u32,
        /// Why.
        fault: crate::MemberCountFault,
    },
    /// A loop of the face the profile is drawn on ([`FaceLoop`]), which
    /// only an evaluation reads.
    FaceLoop(crate::face_loop::FaceLoopRefusal),
}

/// **Where a block's members come from** ([`LoopEntry::Each`]): each
/// value of an index, in order, with `env` at it — the index bound to
/// the value and every definition reaching it bound again
/// ([`crate::Doc::member_envs`]'s environments, over `env`).
pub trait BlockMembers<T> {
    /// The members of `index` over `env`.
    ///
    /// # Errors
    ///
    /// [`crate::MemberCountFault`] where the count does not evaluate,
    /// or is no count an index holds.
    fn members(
        &self,
        index: VarId,
        env: &VarEnv<T>,
    ) -> Result<Vec<(u32, VarEnv<T>)>, crate::MemberCountFault>;
}

impl<P: ProfilePayload, T: Decide> BlockMembers<T> for crate::doc::Doc<P> {
    fn members(
        &self,
        index: VarId,
        env: &VarEnv<T>,
    ) -> Result<Vec<(u32, VarEnv<T>)>, crate::MemberCountFault> {
        // A deleted index leaves its block unresolved, as it leaves
        // every other reader of it.
        let Some(var) = self.var(index) else {
            return Err(crate::MemberCountFault::Count {
                index,
                source: EvalError::UnresolvedVar { var: index },
            });
        };
        if var.def().index().is_none() {
            unreachable!(
                "a block over {index}, which is no index: the edit and load doors refuse it \
                 (`ProgramRefusal::NotAnIndex`)"
            )
        }
        crate::eval::members::members(
            self,
            env.clone(),
            core::slice::from_ref(&index),
            |env: &VarEnv<T>| env,
            |env: &mut VarEnv<T>, at| self.bind_member(env, at),
        )
        .map(|member| {
            member.map(|(at, env)| {
                let [value] = at.as_slice() else {
                    unreachable!("a chain of one index lists one value per member")
                };
                // `MemberCountFault::ADMITS` bounds every value to u32.
                let Ok(value) = u32::try_from(*value) else {
                    unreachable!("a member's value {value} is past the counts an index admits")
                };
                (value, env)
            })
        })
        .collect()
    }
}

impl From<(SlotId, EvalError)> for ProgramResolveFault {
    fn from((slot, source): (SlotId, EvalError)) -> Self {
        Self::Expr { slot, source }
    }
}

impl core::fmt::Display for ProgramResolveFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // The program alone does not say whose it is.
            Self::Expr { slot, source } => {
                write!(f, "slot {}: {source}", slot.label(profile::ReadAs::Loops))
            }
            Self::Trace(refusal) => write!(f, "{refusal}"),
            Self::FaceLoop(refusal) => write!(f, "{refusal}"),
            Self::Unlisted { loop_, index } => write!(
                f,
                "loop {loop_} repeats over index {index}, whose members only a document lists, \
                 and this program was resolved with none"
            ),
            Self::Members { loop_, fault } => match fault {
                crate::MemberCountFault::Count { index, source } => write!(
                    f,
                    "loop {loop_} repeats over index {index}, whose count did not evaluate: \
                     {source}"
                ),
                crate::MemberCountFault::OutOfRange { index, count } => write!(
                    f,
                    "loop {loop_} repeats over index {index}, whose count {count} is not between \
                     {} and {}",
                    crate::MemberCountFault::ADMITS.start(),
                    crate::MemberCountFault::ADMITS.end()
                ),
            },
        }
    }
}

impl core::error::Error for ProgramResolveFault {}

impl LoopProgram {
    /// Resolves this loop's program outside an evaluation, as written
    /// loop `loop_`: a step that lowers against the pen refuses
    /// ([`crate::trace::TraceStepFault::Unevaluated`]).
    ///
    /// # Errors
    ///
    /// [`ProgramResolveFault`].
    pub fn resolve<
        T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
    >(
        &self,
        env: &VarEnv<T>,
        loop_: u32,
    ) -> Result<(Vec<Step<T>>, LoopWrittenAt), ProgramResolveFault> {
        self.resolve_with(env, loop_, loop_ as usize, None)
    }

    /// **Whether a step of this loop reads a trace**
    /// ([`ProfileProgram::reads_a_face`]).
    fn reads_a_trace(&self) -> bool {
        self.any_step(crate::trace::step_reads_a_trace)
    }

    /// **Whether a step of this loop lowers against the pen**
    /// ([`ProfileProgram::resolves_in_an_evaluation`]).
    #[must_use]
    pub fn runs_from_the_pen(&self) -> bool {
        self.any_step(crate::trace::step_runs_from_the_pen)
    }

    fn any_step(&self, is: fn(&ProgramStep) -> bool) -> bool {
        self.chain_steps().iter().any(is)
    }

    /// **Whether this loop is written a step at a time**: a chain. A
    /// complete-loop form is one step, written whole.
    fn writes_a_chain(&self) -> bool {
        match self {
            LoopProgram::Chain(_) => true,
            LoopProgram::Circle { .. }
            | LoopProgram::CircleSplit { .. }
            | LoopProgram::Ellipse { .. }
            | LoopProgram::Rectangle { .. } => false,
        }
    }

    /// **The steps of the chain this loop writes**; none for a
    /// complete-loop form.
    fn chain_steps(&self) -> &[ProgramStep] {
        match self {
            LoopProgram::Chain(steps) => steps,
            LoopProgram::Circle { .. }
            | LoopProgram::CircleSplit { .. }
            | LoopProgram::Ellipse { .. }
            | LoopProgram::Rectangle { .. } => &[],
        }
    }

    /// **This loop as far as it resolves at `env`** ([`LoopShort`]): a
    /// whole loop's centre, or a chain's steps before the first that does
    /// not resolve or that is found from the pen, and its start
    /// ([`profile::path::prefix::loop_anchor`]).
    pub(crate) fn resolved_short(&self, env: &VarEnv<f64>, loop_: u32) -> LoopShort {
        let centre = |centre: &VarId| {
            let args = self.args();
            Leaf { args, env, loop_ }.point(centre).ok()
        };
        match self {
            LoopProgram::Circle { centre: at, .. }
            | LoopProgram::CircleSplit { centre: at, .. }
            | LoopProgram::Ellipse { centre: at, .. }
            | LoopProgram::Rectangle { centre: at, .. } => LoopShort {
                steps: Vec::new(),
                anchor: centre(at),
            },
            LoopProgram::Chain(steps) => {
                // A step found from the pen resolves only through the
                // trace walk (`crate::trace`): the steps before it are
                // read.
                let steps: Vec<Step<f64>> = (steps.iter().enumerate())
                    .take_while(|(_, step)| !crate::trace::step_runs_from_the_pen(step))
                    .map_while(|(i, step)| res_chain_step(step, env, loop_, program_index(i)).ok())
                    .collect();
                let anchor = profile::path::prefix::loop_anchor(&steps);
                LoopShort { steps, anchor }
            }
        }
    }

    /// Resolves this loop's program as written loop `loop_`, drawn as
    /// kernel loop `kernel_loop`, its trace steps reading `traces`
    /// ([`crate::trace`]): the kernel's steps, and the written address
    /// of each ([`LoopWrittenAt`]). Profile geometry is resolved at f64
    /// for the first pass (module docs: the verified asymmetry — C6
    /// structure selection must be lane-identical) and at the lane
    /// scalar for the second.
    ///
    /// # Errors
    ///
    /// [`ProgramResolveFault`]: the failing slot plus the evaluator's refusal,
    /// unaltered, or a trace step's refusal.
    pub fn resolve_with<
        T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
    >(
        &self,
        env: &VarEnv<T>,
        loop_: u32,
        kernel_loop: usize,
        traces: Option<&crate::trace::Traces<'_, T>>,
    ) -> Result<(Vec<Step<T>>, LoopWrittenAt), ProgramResolveFault> {
        // Every written step draws one kernel step, in order.
        let steps = self.resolve_steps(env, loop_, kernel_loop, traces)?;
        let written = LoopWrittenAt::once(loop_, steps.len(), program_index(self.authored_steps()));
        Ok((steps, written))
    }

    fn resolve_steps<
        T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
    >(
        &self,
        env: &VarEnv<T>,
        loop_: u32,
        kernel_loop: usize,
        traces: Option<&crate::trace::Traces<'_, T>>,
    ) -> Result<Vec<Step<T>>, ProgramResolveFault> {
        match self {
            LoopProgram::Chain(steps) if self.runs_from_the_pen() => {
                crate::trace::resolve_chain(steps, env, loop_, kernel_loop, traces)
            }
            LoopProgram::Chain(steps) => Ok(steps
                .iter()
                .enumerate()
                .map(|(i, s)| res_chain_step(s, env, loop_, program_index(i)))
                .collect::<Result<_, _>>()?),
            // A carrier form: its rows and its fields are both read
            // from `self`.
            LoopProgram::Circle { centre, radius } => {
                let args = self.args();
                let res = Leaf { args, env, loop_ };
                Ok(vec![Step::Circle {
                    centre: res.point(centre)?,
                    radius: res.number(radius)?,
                }])
            }
            LoopProgram::CircleSplit {
                centre,
                radius,
                n,
                phase,
            } => {
                let args = self.args();
                let res = Leaf { args, env, loop_ };
                Ok(vec![Step::CircleSplit {
                    centre: res.point(centre)?,
                    radius: res.number(radius)?,
                    n: *n as usize,
                    phase: res.number(phase)?,
                }])
            }
            LoopProgram::Ellipse {
                centre,
                along: [dx, dy],
                a,
                b,
            } => {
                let args = self.args();
                let res = Leaf { args, env, loop_ };
                Ok(vec![Step::Ellipse {
                    centre: res.point(centre)?,
                    along: geom_core::Vec2::new(res.number(dx)?, res.number(dy)?),
                    a: res.number(a)?,
                    b: res.number(b)?,
                }])
            }
            LoopProgram::Rectangle {
                centre,
                width,
                height,
            } => {
                let args = self.args();
                let res = Leaf { args, env, loop_ };
                Ok(vec![Step::Rectangle {
                    centre: res.point(centre)?,
                    width: res.number(width)?,
                    height: res.number(height)?,
                }])
            }
        }
    }
}

// ------------------------------------------------------------------
// ProfileProgram: resolution, equality, the payload impl
// ------------------------------------------------------------------

/// **Resolves a list of loops**, the evaluation pipeline's
/// first stage (then `profile::replay` per loop, then embed +
/// validate).
///
/// Free of [`ProfileProgram`] on purpose: resolution reads the LOOPS
/// and nothing else, and a caller that has loops in hand and no
/// document — a form previewing what it is about to author, a lattice
/// question about which verbs a chain admits — needs no program to
/// ask.
///
/// # Errors
///
/// [`LoopProgram::resolve`]'s, [`ProgramResolveFault::Unlisted`] for a
/// block, and [`ProgramResolveFault::FaceLoop`] for a loop of a face.
pub fn resolve_loops<
    T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
>(
    loops: &[LoopEntry],
    env: &VarEnv<T>,
) -> Result<ResolvedProgram<T>, ProgramResolveFault> {
    resolve_loops_with(loops, env, None, None)
}

/// [`resolve_loops`], its trace steps reading `traces` and its blocks'
/// members listed by `members` (`None` refuses a block,
/// [`ProgramResolveFault::Unlisted`]): each written loop drawn once, and a
/// block ([`LoopEntry::Each`]) once per member, its body at the
/// member's environment, in drawing order. The kernel loops follow the
/// written ones, each block's copies where the block is written; a
/// block whose count is zero draws none.
fn resolve_loops_with<
    T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
>(
    loops: &[LoopEntry],
    env: &VarEnv<T>,
    traces: Option<&crate::trace::Traces<'_, T>>,
    members: Option<&dyn BlockMembers<T>>,
) -> Result<ResolvedProgram<T>, ProgramResolveFault> {
    let mut resolved = ResolvedProgram {
        loops: Vec::with_capacity(loops.len()),
        written: WrittenAt {
            written: written_counts(loops),
            loops: Vec::with_capacity(loops.len()),
            blocks: written_blocks(loops),
        },
    };
    for (li, lp) in loops.iter().enumerate() {
        let loop_ = program_index(li);
        let (index, body) = match lp {
            LoopEntry::Drawn(drawn) => {
                let kernel_loop = resolved.loops.len();
                let (steps, written) = drawn.resolve_with(env, loop_, kernel_loop, traces)?;
                resolved.loops.push(steps);
                resolved.written.loops.push(written);
                continue;
            }
            LoopEntry::Each { index, body } => (index, body),
            LoopEntry::OfFace(of) => {
                let (steps, written) = face_loop_steps(of, li, traces)?;
                resolved.loops.push(steps);
                resolved.written.loops.push(written);
                continue;
            }
        };
        let Some(members) = members else {
            return Err(ProgramResolveFault::Unlisted {
                loop_,
                index: *index,
            });
        };
        let listed = members
            .members(*index, env)
            .map_err(|fault| ProgramResolveFault::Members { loop_, fault })?;
        // A count of zero draws no loop, as a family of zero members
        // has none.
        for (value, at) in listed {
            let kernel_loop = resolved.loops.len();
            let (steps, mut written) = body.resolve_with(&at, loop_, kernel_loop, traces)?;
            written.member = vec![(*index, value)];
            resolved.loops.push(steps);
            resolved.written.loops.push(written);
        }
    }
    Ok(resolved)
}

/// **The steps an evaluation read written loop `li` off its face as**,
/// and where each was written.
///
/// # Errors
///
/// [`ProgramResolveFault::FaceLoop`] outside an evaluation, which alone
/// has the face's body.
fn face_loop_steps<T: Decide>(
    of: &FaceLoop,
    li: usize,
    traces: Option<&crate::trace::Traces<'_, T>>,
) -> Result<(Vec<Step<T>>, LoopWrittenAt), ProgramResolveFault> {
    let loop_ = program_index(li);
    let Some(Some(read)) = traces.map(|t| t.loops.get(li).and_then(Option::as_ref)) else {
        return Err(ProgramResolveFault::FaceLoop(
            crate::face_loop::FaceLoopRefusal {
                loop_,
                of: of.kind(),
                fault: crate::face_loop::FaceLoopFault::Unevaluated,
            },
        ));
    };
    let written = LoopWrittenAt::of_face(loop_, read.sides.clone());
    Ok((read.steps.clone(), written))
}

/// **One loop of a profile resolved on its own**
/// ([`ProfileProgram::resolve_each_loop_with`]): a kernel loop's steps,
/// or a written loop that did not resolve, as far as it does.
pub(crate) type LoopResolved = Result<Vec<Step<f64>>, LoopShort>;

/// **A written loop as far as it resolves**
/// ([`LoopEntry::resolved_short`]).
pub(crate) struct LoopShort {
    /// A chain's steps before the one that stops it.
    pub steps: Vec<Step<f64>>,
    /// Where the loop is, where that resolves.
    pub anchor: Option<geom_core::Point2<f64>>,
}

/// Per written loop, the index it repeats over where it is a block;
/// empty where none is ([`WrittenAt::block`]).
fn written_blocks(loops: &[LoopEntry]) -> Vec<Option<VarId>> {
    let blocks: Vec<Option<VarId>> = loops
        .iter()
        .map(|lp| lp.block().map(|(&index, _)| index))
        .collect();
    if blocks.iter().all(Option::is_none) {
        Vec::new()
    } else {
        blocks
    }
}

/// Per written loop, how many steps it has.
fn written_counts(loops: &[LoopEntry]) -> Vec<u32> {
    loops
        .iter()
        .map(|lp| program_index(lp.authored_steps()))
        .collect()
}

/// **Why written loops did not resolve with no document**
/// ([`resolve_written_loops`]).
#[derive(Debug, Clone, PartialEq)]
pub enum WrittenLoopFault {
    /// A formula the scratch document refuses, as the edit door
    /// refuses it: one that reads a variable by name or a fresh-table
    /// entry, with no document to read.
    Refused(Box<crate::EditError>),
    /// An argument that lowered and did not resolve, at its slot.
    Resolve {
        /// The argument's address.
        slot: SlotId,
        /// The evaluator's refusal.
        source: EvalError,
    },
    /// A step reads a trace, which loops resolved with no document
    /// have none of.
    Trace(crate::trace::TraceRefusal),
    /// A block ([`LoopEntry::Each`]), whose members only a document
    /// lists: loops resolved with none have no index to count.
    Block {
        /// The written loop the block is.
        loop_: u32,
        /// Its index.
        index: VarId,
    },
    /// A loop of a face ([`LoopEntry::OfFace`]), which loops resolved
    /// with no document have no body to read off.
    FaceLoop(crate::face_loop::FaceLoopRefusal),
}

/// **Loops as written, resolved with no document**: each argument
/// lowered to the variable the insert door would mint for it, in a
/// scratch document of its own, and the loops resolved at `f64` in that
/// document's environment. For a caller holding loops it is about to
/// author and no document — a form previewing a sketch.
///
/// # Errors
///
/// [`WrittenLoopFault`]: a formula the scratch document refuses, or an
/// argument that does not resolve.
pub fn resolve_written_loops(
    loops: &[LoopEntry<crate::Formula>],
    tol: geom_core::Tol,
) -> Result<Vec<Vec<Step<f64>>>, WrittenLoopFault> {
    let mut scratch: crate::ProfileDoc =
        crate::Doc::empty(crate::DocumentId::derive("written-loops"), tol);
    let stored = loops
        .iter()
        .enumerate()
        .map(|(li, lp)| {
            if let Some(of) = lp.of_face() {
                return Err(WrittenLoopFault::FaceLoop(
                    crate::face_loop::FaceLoopRefusal {
                        loop_: program_index(li),
                        of: of.kind(),
                        fault: crate::face_loop::FaceLoopFault::Unevaluated,
                    },
                ));
            }
            let scratch = core::cell::RefCell::new(&mut scratch);
            let refused = |refusal| WrittenLoopFault::Refused(Box::new(refusal));
            lp.try_map_slots(
                li,
                &mut |formula| {
                    crate::edit::lower_slot_into(&mut scratch.borrow_mut(), formula)
                        .map_err(refused)
                },
                &mut |seat, point| {
                    crate::edit::lower_read_into(&mut scratch.borrow_mut(), seat, point)
                        .map_err(refused)
                },
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    resolve_loops(&stored, &scratch.var_env::<f64>())
        .map(|resolved| resolved.loops)
        .map_err(|fault| match fault {
            ProgramResolveFault::Expr { slot, source } => {
                WrittenLoopFault::Resolve { slot, source }
            }
            ProgramResolveFault::Trace(refusal) => WrittenLoopFault::Trace(refusal),
            ProgramResolveFault::FaceLoop(refusal) => WrittenLoopFault::FaceLoop(refusal),
            ProgramResolveFault::Unlisted { loop_, index } => {
                WrittenLoopFault::Block { loop_, index }
            }
            ProgramResolveFault::Members { .. } => {
                unreachable!("a program resolved with no document lists no member")
            }
        })
}

impl ProfileProgram {
    /// Resolves every loop — [`resolve_loops`] over this program's own
    /// loops, reading no trace.
    ///
    /// # Errors
    ///
    /// [`LoopProgram::resolve`]'s.
    pub fn resolve<
        T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
    >(
        &self,
        env: &VarEnv<T>,
    ) -> Result<ResolvedProgram<T>, ProgramResolveFault> {
        resolve_loops(&self.loops, env)
    }

    /// Resolves every loop, its trace steps reading `traces` and its
    /// blocks' members listed by `members` (a document,
    /// [`BlockMembers`]): one kernel loop per written loop, and one per
    /// member of a block.
    ///
    /// # Errors
    ///
    /// [`LoopProgram::resolve_with`]'s, and
    /// [`ProgramResolveFault::Members`].
    pub fn resolve_with<
        T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
    >(
        &self,
        env: &VarEnv<T>,
        traces: Option<&crate::trace::Traces<'_, T>>,
        members: &dyn BlockMembers<T>,
    ) -> Result<ResolvedProgram<T>, ProgramResolveFault> {
        resolve_loops_with(&self.loops, env, traces, Some(members))
    }

    /// **Each written loop resolved on its own** at `env`, as
    /// [`Self::resolve_with`] resolves it, in order: each kernel loop of
    /// a loop that resolves, and for a loop that does not one `Err` in
    /// their place, holding it as far as it resolves
    /// ([`LoopEntry::resolved_short`]). What a profile refused at resolve
    /// still writes (`crate::eval::WrittenLoops`): the loops that read no
    /// failing expression, and the steps before it of the one that does.
    pub(crate) fn resolve_each_loop_with(
        &self,
        env: &VarEnv<f64>,
        traces: Option<&crate::trace::Traces<'_, f64>>,
        members: &dyn BlockMembers<f64>,
    ) -> Vec<LoopResolved> {
        let mut out = Vec::with_capacity(self.loops.len());
        for (li, lp) in self.loops.iter().enumerate() {
            let loop_ = program_index(li);
            let kernel_loop = out.len();
            let drawn = match lp {
                LoopEntry::Each { index, body } => {
                    members.members(*index, env).ok().and_then(|listed| {
                        (listed.iter().enumerate())
                            .map(|(k, (_, at))| {
                                let resolved =
                                    body.resolve_with(at, loop_, kernel_loop + k, traces);
                                resolved.ok().map(|(steps, _)| steps)
                            })
                            .collect::<Option<Vec<_>>>()
                    })
                }
                LoopEntry::Drawn(drawn) => {
                    (drawn.resolve_with(env, loop_, kernel_loop, traces).ok())
                        .map(|(steps, _)| vec![steps])
                }
                LoopEntry::OfFace(of) => {
                    (face_loop_steps(of, li, traces).ok()).map(|(steps, _)| vec![steps])
                }
            };
            match drawn {
                Some(steps) => out.extend(steps.into_iter().map(Ok)),
                None => out.push(Err(lp.resolved_short(env, loop_))),
            }
        }
        out
    }

    /// **Whether this program reads a face's body at evaluation**: a step
    /// of it reads a face's trace, or it holds a loop of the face it is
    /// drawn on ([`FaceLoop`]). Its first pass reads the nominal document's.
    #[must_use]
    pub fn reads_a_face(&self) -> bool {
        self.loops.iter().any(LoopEntry::reads_a_trace) || self.holds_a_face_loop()
    }

    /// Whether it holds a loop of the face it is drawn on.
    pub(crate) fn holds_a_face_loop(&self) -> bool {
        self.loops.iter().any(|lp| lp.of_face().is_some())
    }

    /// **The first loop of a face that `lane` read other sides of than
    /// `first`**, the address maps of one evaluation's two passes over this
    /// program, or read in another order; `None` where they agree.
    pub(crate) fn face_loop_walked_apart(
        &self,
        first: &WrittenAt,
        lane: &WrittenAt,
    ) -> Option<crate::face_loop::FaceLoopRefusal> {
        let read = |at: &'_ WrittenAt, li: u32| {
            let of = at.loops().iter().find(|lp| lp.loop_ == li);
            of.map(|lp| lp.sides.clone())
        };
        self.loops.iter().enumerate().find_map(|(li, lp)| {
            let of = lp.of_face()?.kind();
            let loop_ = program_index(li);
            (read(first, loop_) != read(lane, loop_)).then_some(crate::face_loop::FaceLoopRefusal {
                loop_,
                of,
                fault: crate::face_loop::FaceLoopFault::AnotherWalk,
            })
        })
    }

    /// **Whether only an evaluation resolves this program**: it holds a
    /// loop of a face, whose body an evaluation reads, or a step of it lowers
    /// against the pen ([`crate::pen_run`]), whose prefix an evaluation
    /// replays: one that reads a trace, or ends an arc at a written
    /// coordinate, which no run does. The doors, which resolve nothing, judge
    /// only that the profile holds each trace it reads
    /// ([`ProfileProgram::trace_fault`]) and is drawn on the face whose loop
    /// it holds.
    #[must_use]
    pub fn resolves_in_an_evaluation(&self) -> bool {
        self.loops.iter().any(LoopEntry::runs_from_the_pen) || self.holds_a_face_loop()
    }

    /// **Which profile edges one authored step became** (DM8): the
    /// pieces it owns (names README N1, "The edges a step drew are the
    /// pieces it owns"), wherever the walk fills them.
    ///
    /// The map from a document slot's `(loop_, step)` — the coordinates
    /// of `SlotId::Profile` — to the CANONICAL segments those pieces
    /// are: the numbering the emitters, the loft's correspondence and
    /// the viewer's per-segment marks iterate (V3). It READS the record
    /// the evaluation already produced and never re-derives it from the
    /// geometry — a second derivation can disagree with the one the
    /// geometry came from, which is the defect this door exists to not
    /// be. The span GIVES the answer, in the program's own step order,
    /// and the naming anchor carries it into canonical loop and
    /// canonical segment counted from the loop's authored start.
    ///
    /// A canonical segment is a position, not a name: what a published
    /// name spells is the piece's minted step and role
    /// ([`crate::ProfileEdgeRef`]), which the naming anchor pairs with
    /// each canonical segment when the table is published.
    ///
    /// # What it reads
    ///
    /// 1. **The pieces the replay drew** — the answer
    ///    (`profile::ReplayStructure::owned`): which segments of the
    ///    PROGRAM-ORDER chain are pieces this step owns. A step is not
    ///    one segment — an entry verb or a binder owns none, a fillet
    ///    owns its run in and its arc though the step resolving its
    ///    corner fills them, and a carrier form's single step owns the
    ///    whole loop, which is how `circle` and `circle_split` answer
    ///    here with no arm of their own.
    /// 2. **The permutation canonicalization applied**
    ///    (`profile::CanonicalStructure`), read as the naming anchor
    ///    (`eval::anchor`, `LoopAnchor`) exactly as the evaluation reads
    ///    it: which canonical loop this program loop is, and whether its
    ///    traversal was reversed. It carries a program segment to the
    ///    canonical segment it became — the identity for a loop
    ///    authored in its canonical sense, `s ↦ n − 1 − s` for one
    ///    authored against it, the canonical start being the authored
    ///    one.
    /// 3. **Where each kernel loop and step was written** (`written`,
    ///    made by the resolution the record was replayed from): the
    ///    records are the kernel's, and the step asked about is every
    ///    kernel step of every kernel loop the map says drew it.
    ///
    /// # Why the answer is in CANONICAL indices
    ///
    /// Every verb that consumes a profile iterates its canonical
    /// positions, and the canonical form keeps the author's start and
    /// hole order. A loft's sections are the case this settles: its
    /// struts are found on each section's canonical segments, and this
    /// door answers any section through that section's own anchor.
    ///
    /// Not persisted, and not a cache: it is rebuilt from the record
    /// beside the geometry it describes.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError`] — a loop or step this program does not
    /// have, or a record that does not describe it. It refuses rather
    /// than guessing at either.
    pub fn profile_edges_of(
        &self,
        structure: &profile::ProfileStructure,
        written: &WrittenAt,
        loop_: u32,
        step: u32,
    ) -> Result<Vec<CanonicalSegment>, StepSegmentsError> {
        let program = self.written_loop(loop_)?;
        written.describes(loop_, program)?;
        let records = written
            .kernel_loops(loop_)
            .map(|(kernel, at)| self.checked_records(structure, kernel, at))
            .collect::<Result<Vec<_>, _>>()?;
        // A step is asked about once the records are known to be this
        // program's; one no kernel step draws answers nothing.
        let steps = program.authored_steps();
        if step as usize >= steps {
            return Err(StepSegmentsError::NoSuchStep { steps });
        }
        let mut edges = Vec::new();
        for records in &records {
            edges.extend(records.edges_of_step(step)?);
        }
        Ok(edges)
    }

    /// Written loop `loop_`.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError::NoSuchLoop`].
    fn written_loop(&self, loop_: u32) -> Result<&LoopEntry, StepSegmentsError> {
        self.loops
            .get(loop_ as usize)
            .ok_or(StepSegmentsError::NoSuchLoop {
                loops: self.loops.len(),
            })
    }

    /// **The records one kernel loop's answers are read from, checked
    /// once**, `at` its written address.
    ///
    /// Both doors below answer about segments of one loop through one
    /// permutation, and factoring the reading out is what makes that a
    /// property of the code rather than of two copies staying in step:
    /// a per-edge answer and a per-step answer that disagreed about
    /// which permutation the evaluation applied would name two
    /// different walls for one segment.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError`] — a loop this program does not have, or a
    /// record that does not describe it.
    fn checked_records<'p, 'r>(
        &'p self,
        structure: &'r profile::ProfileStructure,
        kernel: usize,
        at: &'r LoopWrittenAt,
    ) -> Result<AnchoredRecords<'p, 'r>, StepSegmentsError> {
        let loop_ = at.loop_;
        let program = self.written_loop(loop_)?;
        let replay = structure
            .replay
            .get(kernel)
            .ok_or(StepSegmentsError::NoRecord { loop_ })?;
        let canonical = structure
            .canonical
            .loops
            .get(kernel)
            .ok_or(StepSegmentsError::NoRecord { loop_ })?;
        // The shape check is `CheckedRecords::new`'s.
        let checked = CheckedRecords::new(program, at, replay, canonical.segments.len())?;
        let naming = crate::eval::derive_naming(&structure.canonical)
            .map_err(|loop_index| StepSegmentsError::LoopOrder { loop_index })?;
        let Some((canonical_loop, anchor)) = naming
            .loops
            .iter()
            .enumerate()
            .find(|(_, a)| a.kernel_loop as usize == kernel)
        else {
            unreachable!(
                "the anchor of a {}-loop record has no entry for its loop {kernel}: \
                 `derive_naming` anchors every loop the record holds",
                structure.canonical.loops.len()
            )
        };
        Ok(AnchoredRecords {
            records: checked,
            canonical_loop: program_index(canonical_loop),
            anchor: *anchor,
        })
    }

    /// **Which radius each of a loop's profile edges is drawn at.**
    ///
    /// The per-EDGE door, read off the replay's own record of which
    /// segment each authored radius drew
    /// (`profile::ReplayStructure::radii`) and addressed through the
    /// same permutation [`ProfileProgram::profile_edges_of`] answers
    /// in — one `checked_records` for both, so the
    /// two cannot disagree about which permutation the evaluation
    /// applied. One door for both loop shapes, which is what lets a
    /// consumer attach a per-edge scalar without asking first which
    /// shape it is holding.
    ///
    /// **Why the record and not the span.** A radius draws a piece of
    /// the step that authors it, and that step's span owns the piece,
    /// but a span holds more than the arc: a `fillet(r)` owns its
    /// straight run in beside its arc, and a fused step holds two or
    /// three radii and owns as many arcs. So a span cannot say which
    /// radius drew which segment, and the record says it, read off the
    /// walk's schedule with the pieces the evaluation drew
    /// (the profile crate's `radius_role` names which radius argument draws
    /// which role) — DM8's rule that this map reads the records the
    /// evaluation produced and never re-derives them.
    ///
    /// **The two shapes.** A carrier form's one step replays to the
    /// whole loop and every segment of it is an arc of that one radius
    /// ([`LoopProgram::carrier_radius`] says why), so the answer is
    /// the step's radius on every edge and the record carries no
    /// emission for it — a per-segment address for a fact that is per
    /// loop. A CHAIN answers one pair per recorded emission.
    ///
    /// An arc no radius argument drew — a bulge, a through-point, a
    /// centre, an end along the heading — is absent from the result, which is an answer and not
    /// a gap: nothing here claims an edge is drawn at a radius, so
    /// nothing downstream attaches a spelling to an edge that is not.
    ///
    /// The answer is in the numbering the published names carry, in
    /// emission order, and is a SUBSET of
    /// [`LoopProgram::step_radii`]'s — the inclusion the content key's
    /// stale-token guard rests on, stated at that feed too. It is read
    /// off every kernel loop `written` says drew loop `loop_`, in
    /// drawing order, each emission at the written step its kernel
    /// step draws.
    ///
    /// # Errors
    ///
    /// [`StepSegmentsError`]: the map's own refusals unaltered — a
    /// loop this program does not have, or a record that does not
    /// describe it — plus the two an emission can be wrong in.
    /// [`StepSegmentsError::EmissionOffTheLoop`] names an emission
    /// crediting a segment the loop does not have, and
    /// [`StepSegmentsError::RadiusNotAnArgument`] one crediting a
    /// radius argument the step it names does not hold (a step past
    /// the end of the program included). Both say the record and the
    /// program are not about each other; neither guesses.
    ///
    pub fn segment_radii(
        &self,
        structure: &profile::ProfileStructure,
        written: &WrittenAt,
        loop_: u32,
    ) -> Result<Vec<(CanonicalSegment, &VarId)>, StepSegmentsError> {
        let program = self.written_loop(loop_)?;
        written.describes(loop_, program)?;
        let mut out = Vec::new();
        for (kernel, at) in written.kernel_loops(loop_) {
            out.extend(self.kernel_segment_radii(structure, kernel, at)?);
        }
        Ok(out)
    }

    /// [`ProfileProgram::segment_radii`] of kernel loop `kernel`, `at`
    /// its written address: the one loop a canonical loop's anchor
    /// names.
    ///
    /// # Errors
    ///
    /// [`ProfileProgram::segment_radii`]'s.
    pub(crate) fn kernel_segment_radii(
        &self,
        structure: &profile::ProfileStructure,
        kernel: usize,
        at: &LoopWrittenAt,
    ) -> Result<Vec<(CanonicalSegment, &VarId)>, StepSegmentsError> {
        let loop_ = at.loop_;
        let checked = self.checked_records(structure, kernel, at)?;
        // The carrier forms answer per LOOP: one step, one radius,
        // every edge of it an arc of that radius. A per-segment
        // address for a per-loop fact is what this arm exists to not
        // invent — but the EDGES it answers are step 0's recorded
        // segments, walked through the same `edges_of_step` the per-step
        // door walks, so a record whose step 0 does not cover the loop
        // is refused here exactly as it is there rather than answered
        // off the canonical segment count.
        if let Some(radius) = checked.records.program.carrier_radius() {
            // And the record must be a carrier's: `circle` and
            // `circle_split` mint their structure directly and emit
            // nothing, so an emission here is a chain's record under a
            // carrier program. Read before the answer, not after the
            // arm has returned.
            if !checked.records.replay.radii.is_empty() {
                return Err(StepSegmentsError::CarrierRecordsEmissions {
                    loop_,
                    emissions: checked.records.replay.radii.len(),
                });
            }
            return Ok(checked
                .edges_of_step(0)?
                .into_iter()
                .map(|e| (e, radius))
                .collect());
        }
        let mut out = Vec::new();
        for emission in &checked.records.replay.radii {
            let step = (checked.records.written).step(emission.step).ok_or(
                StepSegmentsError::EmissionOffTheSteps {
                    loop_,
                    step: emission.step,
                    steps: checked.records.replay.step_count,
                },
            )?;
            let arg = radius_arg_of(emission.role);
            let expr = find_row(checked.records.program.rows(), (step, arg))
                .ok_or(StepSegmentsError::RadiusNotAnArgument { step, arg })?;
            if emission.segment >= checked.records.segments {
                return Err(StepSegmentsError::EmissionOffTheLoop {
                    step,
                    arg,
                    segment: emission.segment,
                    segments: checked.records.segments,
                });
            }
            out.push((checked.edge_of(emission.segment), expr));
        }
        Ok(out)
    }

    /// **One kernel loop's shape as far as its steps follow one
    /// another**: its steps as the kernel walks them
    /// ([`crate::step_handle::step_kernel`]) through
    /// [`profile::chain_so_far`], each step found from the pen judged at
    /// the state the walk leaves it ([`crate::trace::pen_fault_at`]),
    /// and what stops the walk, at the written step `at` says the kernel
    /// step draws; `None` where the loop closes. No value is read, so no
    /// binding, member or tolerance moves it.
    fn loop_shape(
        shapes: &[crate::StepShape],
        at: &LoopWrittenAt,
    ) -> (profile::ChainShape, Option<ProgramRefusal>) {
        let loop_ = at.loop_;
        let forms: Vec<profile::StepForm> = shapes
            .iter()
            .copied()
            .map(crate::step_handle::step_kernel)
            .collect();
        // A pen step's lowering runs before the replay reaches it, so
        // its refusal stands ahead of the walk's at the same step.
        if let Some((step, refusal)) = crate::trace::pen_fault_at(shapes, at) {
            let (shape, _) = profile::chain_so_far(&forms[..step]);
            return (shape, Some(ProgramRefusal::Trace(refusal)));
        }
        let (shape, fault) = profile::chain_so_far(&forms);
        let refusal = fault.map(|fault| match fault.kind {
            profile::ShapeFaultKind::Lattice { verb } => ProgramRefusal::Transition {
                loop_,
                step: at.written_point(fault.step),
                state: fault.state,
                verb,
            },
            profile::ShapeFaultKind::Order(order) => ProgramRefusal::Order {
                loop_,
                step: at.written_point(fault.step),
                kind: order.kind(),
                rendered: order.to_string(),
            },
        });
        (shape, refusal)
    }

    /// **The steps the kernel walks, values erased**: per kernel loop
    /// its step shapes in drawing order, and where each loop and step
    /// was written ([`WrittenAt`]).
    ///
    /// Without values a block's members are unknown, so each block
    /// ([`LoopEntry::Each`]) is drawn ONCE, as a representative
    /// kernel loop with an empty member, read as "any member": every
    /// member draws the body's same step shapes. This is not the
    /// lowering [`ProfileProgram::resolve_with`] makes, which draws one
    /// kernel loop per member (or none), each with its member; readers
    /// that spell a block's pieces reconcile the two through
    /// [`WrittenAt::block`] ([`ProfilePartition::denotes`] adds the
    /// member, [`ProfilePartition::written`] takes it off).
    #[must_use]
    pub fn walk(&self) -> (Vec<Vec<crate::StepShape>>, WrittenAt) {
        let mut shapes = Vec::with_capacity(self.loops.len());
        let mut drawn = Vec::with_capacity(self.loops.len());
        for lp in &self.loops {
            let loop_shapes = lp.shape();
            drawn.push(loop_shapes.len());
            shapes.push(loop_shapes);
        }
        let mut written = WrittenAt::once(written_counts(&self.loops), &drawn);
        written.blocks = written_blocks(&self.loops);
        (shapes, written)
    }

    /// **What of this program no edit can be on the way to**
    /// ([`ProfilePayload::door_fault`]): a
    /// complete-loop form whose one step refuses at every value, which
    /// is a split circle's written count; and a step that reads a trace
    /// this profile does not hold ([`ProfileProgram::trace_fault`]).
    ///
    /// # Errors
    ///
    /// [`ProgramRefusal::Order`] or [`ProgramRefusal::Trace`], in that
    /// order.
    pub fn door_fault(&self) -> Result<(), ProgramRefusal> {
        let written = self.shape().into_iter().zip(&self.loops);
        for (drawn, lp) in written {
            if lp.of_face().is_some() {
                continue;
            }
            if let (Some(refusal), false) = (drawn.stopped, lp.writes_a_chain()) {
                return Err(refusal);
            }
        }
        self.trace_fault()
    }

    /// **The first step that reads a trace this profile does not
    /// hold**: a trace read with the profile drawn on no frame
    /// ([`crate::trace::TraceStepFault::Undrawn`]), or a crossing of a
    /// face past the ones it traces
    /// ([`crate::trace::TraceStepFault::NoSuchFace`]). Read off the
    /// program and its `on` alone, so the doors refuse it rather than
    /// evaluation.
    ///
    /// # Errors
    ///
    /// [`ProgramRefusal::Trace`].
    pub fn trace_fault(&self) -> Result<(), ProgramRefusal> {
        let traced = self.on.as_ref().map(|on| on.faces.len());
        for (li, lp) in self.loops.iter().enumerate() {
            for (si, step) in lp.chain_steps().iter().enumerate() {
                if !crate::trace::step_reads_a_trace(step) {
                    continue;
                }
                let faces = crate::trace::crossed_faces(step);
                let (face, fault) = match traced {
                    None => (
                        faces.first().copied(),
                        crate::trace::TraceStepFault::Undrawn,
                    ),
                    Some(traced) => match faces.iter().find(|&&at| at as usize >= traced) {
                        Some(&at) => (
                            Some(at),
                            crate::trace::TraceStepFault::NoSuchFace { traced },
                        ),
                        None => continue,
                    },
                };
                return Err(ProgramRefusal::Trace(crate::trace::TraceRefusal {
                    loop_: program_index(li),
                    step: u32::try_from(si).unwrap_or(u32::MAX),
                    face,
                    fault,
                }));
            }
        }
        Ok(())
    }

    /// **The partition this program's structure draws at generic
    /// values** ([`ProfilePartition`]), each piece spelled with the id
    /// its written step was minted (`names/README.md`, "N1, the profile
    /// pieces"). A block's loop is its one representative
    /// ([`ProfileProgram::walk`]), its pieces spelled with no member,
    /// standing for that piece at every member. A piece absent here,
    /// read so, is absent at every value; one present may still go
    /// undrawn at some (a run that fits `Zero`, a block at count 0). A
    /// loop whose steps do not close it draws the pieces of the steps
    /// before the one that stops it.
    ///
    /// # Errors
    ///
    /// [`ProgramRefusal::Unminted`] and [`ProgramRefusal::StepIds`].
    pub fn partition(&self) -> Result<ProfilePartition, ProgramRefusal> {
        let mut partition = ProfilePartition::default();
        for drawn in self.drawn()? {
            partition.add_loop(&drawn);
        }
        for (lp, ids) in self.loops.iter().zip(&self.ids) {
            partition.openings.extend(ids.first());
            if let Some((&index, _)) = lp.block() {
                partition
                    .blocks
                    .extend(ids.iter().map(|&step| (step, index)));
            }
            if lp.of_face().is_some() {
                partition.of_face.extend(ids);
            }
        }
        Ok(partition)
    }

    /// Per kernel loop, the pieces its walk's schedule fills, in drawing
    /// order ([`Drawn`]), spelled with the id of the written step that
    /// owns it and the member that step is drawn at.
    fn drawn(&self) -> Result<Vec<Vec<Drawn>>, ProgramRefusal> {
        if !self.carries_step_ids() {
            return Err(ProgramRefusal::Unminted);
        }
        self.check_id_shape().map_err(ProgramRefusal::StepIds)?;
        Ok(self
            .shape()
            .into_iter()
            .map(|LoopShape { shape, at, .. }| {
                let ids = &self.ids[at.loop_ as usize];
                shape
                    .pieces()
                    .into_iter()
                    .zip(shape.continues())
                    .zip(&shape.straight)
                    .map(|((p, continues), &straight)| Drawn {
                        piece: at.piece(ids, &p).into(),
                        continues,
                        straight,
                    })
                    .collect()
            })
            .collect())
    }

    /// Every kernel loop's shape ([`ProfileProgram::loop_shape`]), in
    /// drawing order ([`ProfileProgram::walk`]).
    fn shape(&self) -> Vec<LoopShape> {
        let (shapes, written) = self.walk();
        shapes
            .iter()
            .zip(written.loops)
            .map(|(shapes, at)| {
                let (shape, stopped) = Self::loop_shape(shapes, &at);
                LoopShape { shape, at, stopped }
            })
            .collect()
    }

    /// Resolve under `env`, replay every loop and validate the assembled
    /// profile, keeping what it recorded ([`Replayed`]): what
    /// [`ProfileProgram::pieces`] names the canonical positions from.
    fn validated(&self, env: &VarEnv<f64>, tol: Tol) -> Result<Replayed, ProgramRefusal> {
        let resolved = self.resolve(env).map_err(|fault| match fault {
            ProgramResolveFault::Expr { slot, source } => ProgramRefusal::Resolve { slot, source },
            ProgramResolveFault::Trace(refusal) => ProgramRefusal::Trace(refusal),
            ProgramResolveFault::FaceLoop(refusal) => ProgramRefusal::FaceLoop(refusal),
            ProgramResolveFault::Unlisted { loop_, index } => {
                ProgramRefusal::Unlisted { loop_, index }
            }
            ProgramResolveFault::Members { .. } => {
                unreachable!("a program resolved with no document lists no member")
            }
        })?;
        Self::validate_resolved(resolved, tol)
    }

    /// [`ProfileProgram::validated`] past its resolution: replay every
    /// kernel loop of `resolved` and validate the assembled profile.
    fn validate_resolved(
        resolved: ResolvedProgram<f64>,
        tol: Tol,
    ) -> Result<Replayed, ProgramRefusal> {
        let (replayed, records, written) = Self::replay_records(resolved, tol)?;
        // A profile is 2-D, its plane its own `xy`: what this door
        // checks is the LOOPS — closure, orientation, no
        // self-intersection. The loops are the replay's own construction, so validation
        // decides no arc's consistency checks (D1).
        let replayed = profile::ConstructedProfile::new(profile::SketchPlane::xy(), replayed);
        let (_, canonical) = replayed
            .validate_recording(tol)
            .map_err(ProgramRefusal::Validate)?;
        Ok((records, canonical, written))
    }

    /// **The piece every canonical position of this program is**, under
    /// `env`: per canonical loop, the locator each canonical segment and
    /// each canonical vertex is named by (`names/README.md`, "N1, the
    /// profile pieces") — what the sweeps over this profile name each
    /// wall, rim and vertex by, answered without evaluating a document.
    ///
    /// The one door for a caller that spells a name by a position it
    /// can see — "the wall this profile's third segment sweeps" —
    /// before any evaluation exists to select from. The answer spells
    /// the piece, so it stays the name of that piece whatever later
    /// moves the position.
    ///
    /// # Errors
    ///
    /// [`ProgramRefusal::Resolve`], [`ProgramRefusal::Transition`],
    /// [`ProgramRefusal::Geometry`], [`ProgramRefusal::Validate`] and
    /// [`ProgramRefusal::Trace`] at `env`; [`ProgramRefusal::Unminted`] for a
    /// program whose steps carry no ids
    /// ([`ProfileProgram::carries_step_ids`]); and
    /// [`ProgramRefusal::StepIds`] for ids not shaped one list per
    /// loop and one id per authored step.
    pub fn pieces(
        &self,
        env: &VarEnv<f64>,
        tol: Tol,
    ) -> Result<crate::eval::ProfilePieces, ProgramRefusal> {
        if !self.carries_step_ids() {
            return Err(ProgramRefusal::Unminted);
        }
        self.check_id_shape().map_err(ProgramRefusal::StepIds)?;
        let (records, canonical, written) = self.validated(env, tol)?;
        let naming = crate::eval::validated_naming(&canonical);
        Ok(crate::eval::ProfilePieces::publish(
            &naming, &records, &written, &self.ids,
        ))
    }

    /// [`ProfileProgram::pieces`] with its blocks' members listed by
    /// `members` (a document, [`BlockMembers`]), so a program holding a
    /// block answers as the evaluation draws it; `None` where the
    /// program does not build at `env`, or carries no ids shaped like
    /// it. Read where the answer is only whether a piece bounds a run
    /// (`coincide`): a refusal here would name kernel loops, which only
    /// the evaluation's own refusals map to written ones.
    pub(crate) fn pieces_listed(
        &self,
        env: &VarEnv<f64>,
        tol: Tol,
        members: &dyn BlockMembers<f64>,
    ) -> Option<crate::eval::ProfilePieces> {
        if !self.carries_step_ids() || self.check_id_shape().is_err() {
            return None;
        }
        let resolved = self.resolve_with(env, None, members).ok()?;
        let (records, canonical, written) = Self::validate_resolved(resolved, tol).ok()?;
        let naming = crate::eval::validated_naming(&canonical);
        Some(crate::eval::ProfilePieces::publish(
            &naming, &records, &written, &self.ids,
        ))
    }

    /// **Whether this program's steps carry ids.** A program of loops
    /// no door has minted ids for carries NO lists: an empty
    /// [`ProfileProgram::ids`] over loops is the one spelling of
    /// "unminted". A program of no loops has no step to carry one, so
    /// minted or not it carries every id it has. Any list at all — even
    /// an empty one, or a malformed set — is ids someone supplied
    /// ([`ProfileProgram::holds_id_lists`]), which every reader checks
    /// for shape.
    #[must_use]
    pub fn carries_step_ids(&self) -> bool {
        self.holds_id_lists() || self.loops.is_empty()
    }

    /// **Whether this program holds any id list**: what the insert door
    /// refuses as ids the caller supplied ([`StepIdFault::Preminted`]).
    fn holds_id_lists(&self) -> bool {
        !self.ids.is_empty()
    }

    /// **The ids are shaped like the program**: one list per loop, and
    /// one id per authored step of that loop.
    ///
    /// # Errors
    ///
    /// [`StepIdFault::LoopCount`] or [`StepIdFault::Shape`].
    pub(crate) fn check_id_shape(&self) -> Result<(), StepIdFault> {
        if self.ids.len() != self.loops.len() {
            return Err(StepIdFault::LoopCount {
                loops: self.loops.len(),
                given: self.ids.len(),
            });
        }
        for (li, (lp, ids)) in self.loops.iter().zip(&self.ids).enumerate() {
            if ids.len() != lp.authored_steps() {
                return Err(StepIdFault::Shape {
                    loop_: program_index(li),
                    authored: lp.authored_steps(),
                    given: ids.len(),
                });
            }
        }
        Ok(())
    }

    /// The check's first two rungs — resolve under `env`, replay every
    /// loop recording — and what they produce: the replayed loops, each
    /// loop's structure record, and where each was written. Validation
    /// is the third rung, [`ProfileProgram::validated`]'s.
    fn replay_records(
        resolved: ResolvedProgram<f64>,
        tol: Tol,
    ) -> Result<Recorded, ProgramRefusal> {
        let mut loops = Vec::with_capacity(resolved.loops.len());
        let mut records = Vec::with_capacity(resolved.loops.len());
        for (steps, at) in resolved.loops.iter().zip(&resolved.written.loops) {
            let (lp, record) = profile::replay_recording(steps, tol).map_err(|e| {
                let (loop_, step) = (at.loop_, at.written_point(e.step()));
                match e.kind {
                    profile::ReplayErrorKind::Transition { state, verb } => {
                        ProgramRefusal::Transition {
                            loop_,
                            step,
                            state,
                            verb,
                        }
                    }
                    profile::ReplayErrorKind::Path(ref source) => ProgramRefusal::Geometry {
                        loop_,
                        step,
                        kind: source.kind(),
                        rendered: source.to_string(),
                    },
                }
            })?;
            loops.push(lp);
            records.push(record);
        }
        Ok((loops, records, resolved.written))
    }
}

/// One kernel loop's shape as far as its steps follow one another
/// ([`ProfileProgram::loop_shape`]).
struct LoopShape {
    /// The shape of the steps walked.
    shape: profile::ChainShape,
    /// Where the loop was written.
    at: LoopWrittenAt,
    /// What stops the walk, `None` where the loop closes.
    stopped: Option<ProgramRefusal>,
}

/// **What [`ProfileProgram::replay_records`] produces**: the replayed
/// kernel loops, each one's structure record, and where each was
/// written.
type Recorded = (
    Vec<profile::ConstructedLoop<f64>>,
    Vec<profile::ReplayStructure>,
    WrittenAt,
);

impl PartialEq for ProfileProgram {
    /// The slots by variable, structure structurally: a stored program
    /// holds no float of its own.
    fn eq(&self, other: &Self) -> bool {
        let Self { loops, ids, on } = self;
        loops == &other.loops && ids == &other.ids && on == &other.on
    }
}

impl<L: crate::expr::LeafSet> PartialEq for ProfileProgram<crate::expr::ExprTree<L>>
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    /// BIT equality (struct docs): expressions by `Expr::bit_eq`,
    /// structure structurally.
    fn eq(&self, other: &Self) -> bool {
        // A field added to `ProfileProgram` is an E0027 at the two
        // patterns below. The vocabulary underneath is held the same
        // way and by the compiler alone: `entry_bit_eq` and the four
        // functions below it match every variant by name and bind
        // every field of each, so a new loop shape is an E0004 and a
        // new field on an existing one an E0027, at each of them.
        let Self { loops, ids, on } = self;
        let Self {
            loops: other_loops,
            ids: other_ids,
            on: other_on,
        } = other;
        ids == other_ids
            && on == other_on
            && loops.len() == other_loops.len()
            && loops
                .iter()
                .zip(other_loops)
                .all(|(a, b)| entry_bit_eq(a, b))
    }
}

/// Structural equality with Exprs compared by bits.
fn entry_bit_eq<L: crate::expr::LeafSet>(
    a: &LoopEntry<crate::expr::ExprTree<L>>,
    b: &LoopEntry<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    match (a, b) {
        (LoopEntry::Drawn(a), LoopEntry::Drawn(b)) => loop_bit_eq(a, b),
        (
            LoopEntry::Each {
                index: ka,
                body: ba,
            },
            LoopEntry::Each {
                index: kb,
                body: bb,
            },
        ) => ka.bit_eq(kb) && loop_bit_eq(ba, bb),
        (LoopEntry::OfFace(a), LoopEntry::OfFace(b)) => a == b,
        // Spelled by first element, as `loop_bit_eq`'s last arm is.
        (LoopEntry::Drawn(_) | LoopEntry::Each { .. } | LoopEntry::OfFace(_), _) => false,
    }
}

/// [`entry_bit_eq`] of a loop of the vocabulary.
fn loop_bit_eq<L: crate::expr::LeafSet>(
    a: &LoopProgram<crate::expr::ExprTree<L>>,
    b: &LoopProgram<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    match (a, b) {
        (LoopProgram::Chain(x), LoopProgram::Chain(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(s, t)| step_bit_eq(s, t))
        }
        (
            LoopProgram::Circle {
                centre: ca,
                radius: ra,
            },
            LoopProgram::Circle {
                centre: cb,
                radius: rb,
            },
        ) => point_bit_eq::<L>(ca, cb) && ra.bit_eq(rb),
        (
            LoopProgram::CircleSplit {
                centre: ca,
                radius: ra,
                n: na,
                phase: pa,
            },
            LoopProgram::CircleSplit {
                centre: cb,
                radius: rb,
                n: nb,
                phase: pb,
            },
        ) => point_bit_eq::<L>(ca, cb) && ra.bit_eq(rb) && na == nb && pa.bit_eq(pb),
        (
            LoopProgram::Ellipse {
                centre: ca,
                along: da,
                a: aa,
                b: ba,
            },
            LoopProgram::Ellipse {
                centre: cb,
                along: db,
                a: ab,
                b: bb,
            },
        ) => point_bit_eq::<L>(ca, cb) && pair_bit_eq(da, db) && aa.bit_eq(ab) && ba.bit_eq(bb),
        (
            LoopProgram::Rectangle {
                centre: ca,
                width: wa,
                height: ha,
            },
            LoopProgram::Rectangle {
                centre: cb,
                width: wb,
                height: hb,
            },
        ) => point_bit_eq::<L>(ca, cb) && wa.bit_eq(wb) && ha.bit_eq(hb),
        // Different variants are unequal — spelled over the whole
        // vocabulary by first element rather than swept up by a
        // catch-all. That is what makes the answer for a variant added
        // to `LoopProgram` a compile error here: under a catch-all it
        // would compare unequal to ITSELF, and the D7 replay identity
        // and the document diff both read this answer, so a program
        // that never changed would report as changed. The same holds
        // for the three functions below.
        (
            LoopProgram::Chain(_)
            | LoopProgram::Circle { .. }
            | LoopProgram::CircleSplit { .. }
            | LoopProgram::Ellipse { .. }
            | LoopProgram::Rectangle { .. },
            _,
        ) => false,
    }
}

/// A point argument's read, a coordinate written in place by its bits.
fn point_bit_eq<L: crate::expr::LeafSet>(a: &L::Read, b: &L::Read) -> bool {
    let (x, y) = (L::read_numbers(a), L::read_numbers(b));
    if x.is_empty() || y.is_empty() {
        return a == b;
    }
    x.len() == y.len()
        && x.iter()
            .zip(&y)
            .all(|((at, e), (other_at, other))| at == other_at && e.bit_eq(other))
}

fn pair_bit_eq<L: crate::expr::LeafSet>(
    a: &[crate::expr::ExprTree<L>; 2],
    b: &[crate::expr::ExprTree<L>; 2],
) -> bool {
    a[0].bit_eq(&b[0]) && a[1].bit_eq(&b[1])
}

fn target_bit_eq<L: crate::expr::LeafSet>(
    a: &ProgramTarget<crate::expr::ExprTree<L>>,
    b: &ProgramTarget<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    match (a, b) {
        (ProgramTarget::Start, ProgramTarget::Start) => true,
        (ProgramTarget::StartArriving, ProgramTarget::StartArriving) => true,
        (ProgramTarget::Point(x), ProgramTarget::Point(y)) => point_bit_eq::<L>(x, y),
        (
            ProgramTarget::OnTrace { face, crossing },
            ProgramTarget::OnTrace {
                face: other_face,
                crossing: other_crossing,
            },
        ) => face == other_face && crossing == other_crossing,
        (ProgramTarget::AtX(x), ProgramTarget::AtX(y))
        | (ProgramTarget::AtY(x), ProgramTarget::AtY(y)) => x.bit_eq(y),
        (
            ProgramTarget::Start
            | ProgramTarget::StartArriving
            | ProgramTarget::Point(_)
            | ProgramTarget::OnTrace { .. }
            | ProgramTarget::AtX(_)
            | ProgramTarget::AtY(_),
            _,
        ) => false,
    }
}

fn direction_bit_eq<L: crate::expr::LeafSet>(
    a: &ProgramDirection<crate::expr::ExprTree<L>>,
    b: &ProgramDirection<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    use ProgramDirection as D;
    match (a, b) {
        (D::Angle(x), D::Angle(y)) => x.bit_eq(y),
        (D::Toward { dx: xa, dy: ya }, D::Toward { dx: xb, dy: yb }) => {
            xa.bit_eq(xb) && ya.bit_eq(yb)
        }
        (D::Angle(_) | D::Toward { .. }, _) => false,
    }
}

fn directed_target_bit_eq<L: crate::expr::LeafSet>(
    a: &ProgramDirectedTarget<crate::expr::ExprTree<L>>,
    b: &ProgramDirectedTarget<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    use ProgramDirectedTarget as D;
    match (a, b) {
        (D::Point { p: pa, dir: da }, D::Point { p: pb, dir: db }) => {
            point_bit_eq::<L>(pa, pb) && direction_bit_eq(da, db)
        }
        (D::Start { dir: da }, D::Start { dir: db }) => direction_bit_eq(da, db),
        (D::StartArriving, D::StartArriving) => true,
        (D::Point { .. } | D::Start { .. } | D::StartArriving, _) => false,
    }
}

fn spec_bit_eq<L: crate::expr::LeafSet>(
    a: &ProgramArcData<crate::expr::ExprTree<L>>,
    b: &ProgramArcData<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    use ProgramArcData as S;
    match (a, b) {
        (S::Radius { r: ra, side: sa }, S::Radius { r: rb, side: sb }) => ra.bit_eq(rb) && sa == sb,
        (S::Bulge { target: ta, b: ba }, S::Bulge { target: tb, b: bb }) => {
            target_bit_eq(ta, tb) && ba.bit_eq(bb)
        }
        (S::Via { q: qa, target: ta }, S::Via { q: qb, target: tb }) => {
            point_bit_eq::<L>(qa, qb) && target_bit_eq(ta, tb)
        }
        (
            S::Center {
                c: ca,
                winding: wa,
                target: ta,
            },
            S::Center {
                c: cb,
                winding: wb,
                target: tb,
            },
        ) => point_bit_eq::<L>(ca, cb) && wa == wb && target_bit_eq(ta, tb),
        (
            S::Sweep {
                r: ra,
                side: sa,
                angle: aa,
            },
            S::Sweep {
                r: rb,
                side: sb,
                angle: ab,
            },
        ) => ra.bit_eq(rb) && sa == sb && aa.bit_eq(ab),
        (
            S::ArcLen {
                r: ra,
                side: sa,
                len: la,
            },
            S::ArcLen {
                r: rb,
                side: sb,
                len: lb,
            },
        ) => ra.bit_eq(rb) && sa == sb && la.bit_eq(lb),
        (S::End { target: ta }, S::End { target: tb }) => target_bit_eq(ta, tb),
        (
            S::Radius { .. }
            | S::Bulge { .. }
            | S::Via { .. }
            | S::Center { .. }
            | S::Sweep { .. }
            | S::ArcLen { .. }
            | S::End { .. },
            _,
        ) => false,
    }
}

fn step_bit_eq<L: crate::expr::LeafSet>(
    a: &ProgramStep<crate::expr::ExprTree<L>>,
    b: &ProgramStep<crate::expr::ExprTree<L>>,
) -> bool
where
    crate::expr::ExprTree<L>: crate::expr::Slot<Read = L::Read>,
{
    use ProgramStep as P;
    match (a, b) {
        (P::Start(x), P::Start(y)) | (P::At(x), P::At(y)) | (P::FarEndTo(x), P::FarEndTo(y)) => {
            point_bit_eq::<L>(x, y)
        }
        (P::Angle(x), P::Angle(y))
        | (P::Turn(x), P::Turn(y))
        | (P::Line(x), P::Line(y))
        | (P::Fillet(x), P::Fillet(y)) => x.bit_eq(y),
        (P::Toward { dx: xa, dy: ya }, P::Toward { dx: xb, dy: yb }) => {
            xa.bit_eq(xb) && ya.bit_eq(yb)
        }
        (P::Tangent, P::Tangent) | (P::Cusp, P::Cusp) | (P::CloseTo, P::CloseTo) => true,
        (P::AlongTrace { sense: a }, P::AlongTrace { sense: b }) => a == b,
        (P::LineTo(x), P::LineTo(y)) => target_bit_eq(x, y),
        (P::ArcOnto(x), P::ArcOnto(y)) => directed_target_bit_eq(x, y),
        (P::ArcTo(x), P::ArcTo(y)) => spec_bit_eq(x, y),
        (
            P::EllipseTo {
                c: ca,
                along: aa,
                factor: fa,
                winding: wa,
                target: ta,
            },
            P::EllipseTo {
                c: cb,
                along: ab,
                factor: fb,
                winding: wb,
                target: tb,
            },
        ) => {
            point_bit_eq::<L>(ca, cb)
                && pair_bit_eq(aa, ab)
                && fa.bit_eq(fb)
                && wa == wb
                && target_bit_eq(ta, tb)
        }
        (
            P::FilletArc {
                radius: ra,
                spec: sa,
            },
            P::FilletArc {
                radius: rb,
                spec: sb,
            },
        ) => ra.bit_eq(rb) && spec_bit_eq(sa, sb),
        (
            P::ArcFillet {
                spec: sa,
                radius: ra,
            },
            P::ArcFillet {
                spec: sb,
                radius: rb,
            },
        ) => spec_bit_eq(sa, sb) && ra.bit_eq(rb),
        (
            P::ArcFilletArc {
                spec: sa,
                radius: ra,
                spec2: s2a,
            },
            P::ArcFilletArc {
                spec: sb,
                radius: rb,
                spec2: s2b,
            },
        ) => spec_bit_eq(sa, sb) && ra.bit_eq(rb) && spec_bit_eq(s2a, s2b),
        (
            P::Start(_)
            | P::At(_)
            | P::Angle(_)
            | P::Toward { .. }
            | P::Tangent
            | P::Cusp
            | P::Turn(_)
            | P::Line(_)
            | P::LineTo(_)
            | P::ArcTo(_)
            | P::EllipseTo { .. }
            | P::ArcOnto(_)
            | P::Fillet(_)
            | P::FilletArc { .. }
            | P::ArcFillet { .. }
            | P::ArcFilletArc { .. }
            | P::AlongTrace { .. }
            | P::FarEndTo(_)
            | P::CloseTo,
            _,
        ) => false,
    }
}

impl<S: crate::expr::Slot> SlotPayload<S> for ProfileProgram<S> {
    fn rows(&self) -> Vec<((u32, u32, StepArg), &S)> {
        let mut out = Vec::new();
        for (li, lp) in self.loops.iter().enumerate() {
            let loop_ = program_index(li);
            let rows = lp.rows().into_iter();
            out.extend(rows.map(|((step, arg), e)| ((loop_, step, arg), e)));
        }
        out
    }
    fn rows_mut(&mut self) -> Vec<((u32, u32, StepArg), &mut S)> {
        let mut out = Vec::new();
        for (li, lp) in self.loops.iter_mut().enumerate() {
            let loop_ = program_index(li);
            let rows = lp.rows_mut().into_iter();
            out.extend(rows.map(|((step, arg), e)| ((loop_, step, arg), e)));
        }
        out
    }
    fn args(&self) -> Vec<PlacedArg<'_, S, S::Read>> {
        let mut out = Vec::new();
        for (li, lp) in self.loops.iter().enumerate() {
            let loop_ = program_index(li);
            out.extend(
                lp.args()
                    .into_iter()
                    .map(|(step, row)| ((loop_, step), row)),
            );
        }
        out
    }
    fn read_rows(&self) -> Vec<(crate::OperandSlot, &S::Read)> {
        let on = self.on.iter().flat_map(DrawnOn::rows);
        let loops = self.loops.iter().enumerate();
        on.chain(loops.flat_map(|(li, lp)| lp.read_rows(li)))
            .collect()
    }
    fn read_rows_mut(&mut self) -> Vec<(crate::OperandSlot, &mut S::Read)> {
        let on = self.on.iter_mut().flat_map(DrawnOn::rows_mut);
        let loops = self.loops.iter_mut().enumerate();
        on.chain(loops.flat_map(|(li, lp)| lp.read_rows_mut(li)))
            .collect()
    }
}

/// The operand row of a point argument of step `step` in loop `loop_`;
/// `None` for a number's.
fn point_row<N, R>(loop_: usize, step: u32, row: ArgRow<N, R>) -> Option<(crate::OperandSlot, R)> {
    let loop_ = program_index(loop_);
    match row {
        ArgRow::Point(arg, read) => Some((crate::OperandSlot::Point { loop_, step, arg }, read)),
        ArgRow::Number(..) => None,
    }
}

/// The rows of the coordinates `numbers` that the point `point` of step
/// `step` is written by in place.
fn coordinate_rows<E>(
    step: u32,
    point: PointArg,
    numbers: Vec<(crate::pose2::Pose2Number, E)>,
) -> impl Iterator<Item = ((u32, StepArg), E)> {
    numbers.into_iter().filter_map(move |(at, e)| match at {
        crate::pose2::Pose2Number::Coordinate(along) => {
            Some(((step, StepArg::Coordinate { point, along }), e))
        }
        crate::pose2::Pose2Number::Move(_) => None,
    })
}

impl ProfilePayload for ProfileProgram {
    type Authored = ProfileProgram<crate::Formula>;
    fn evaluable(doc: &crate::doc::Doc<Self>) -> Option<&crate::doc::Doc<ProfileProgram>> {
        Some(doc)
    }
    fn lower<E>(
        authored: &Self::Authored,
        f: &mut dyn FnMut(&crate::Formula) -> Result<VarId, E>,
        read: &mut dyn FnMut(crate::OperandSlot, &crate::Operand) -> Result<VarId, E>,
    ) -> Result<Self, E> {
        authored.try_map_slots(&mut |slot| f(slot), read)
    }
    fn authored_with(
        &self,
        reader: &mut dyn FnMut(VarId, Dimension) -> crate::Formula,
        operand: &mut dyn FnMut(VarId) -> crate::Operand,
    ) -> Self::Authored {
        let on = self.on.as_ref().map(|on| {
            let Ok(on) =
                on.try_map(&mut |_, &var| Ok::<_, core::convert::Infallible>(operand(var)));
            on
        });
        ProfileProgram {
            loops: self
                .loops
                .iter()
                .map(|lp| lp.authored_with(reader, operand))
                .collect(),
            ids: self.ids.clone(),
            on,
        }
    }

    fn door_fault(&self) -> Result<(), ProgramRefusal> {
        ProfileProgram::door_fault(self)
    }
    fn blocks(&self) -> Vec<(u32, VarId)> {
        self.loops
            .iter()
            .enumerate()
            .filter_map(|(li, lp)| Some((program_index(li), *lp.block()?.0)))
            .collect()
    }

    fn path_fault(&self) -> Result<(), ProgramRefusal> {
        let fault = match self.loops.as_slice() {
            _ if self.on.is_some() => PathFault::DrawnOn,
            [entry] => match entry {
                LoopEntry::Drawn(LoopProgram::Chain(_)) => return Ok(()),
                LoopEntry::Drawn(
                    LoopProgram::Circle { .. }
                    | LoopProgram::CircleSplit { .. }
                    | LoopProgram::Ellipse { .. }
                    | LoopProgram::Rectangle { .. },
                ) => PathFault::CompleteLoop,
                LoopEntry::Each { .. } => PathFault::Block,
                LoopEntry::OfFace(_) => PathFault::OfFace,
            },
            loops => PathFault::LoopCount { loops: loops.len() },
        };
        Err(ProgramRefusal::NotAPath(fault))
    }
    fn partition(&self) -> Result<ProfilePartition, ProgramRefusal> {
        ProfileProgram::partition(self)
    }
    fn loops(&self) -> Option<&[LoopEntry]> {
        Some(&self.loops)
    }
    fn step_ids(&self) -> Option<&[Vec<StepId>]> {
        Some(&self.ids)
    }
    fn with_program(&self, loops: Vec<LoopEntry>, ids: Vec<Vec<StepId>>) -> Option<Self> {
        Some(Self {
            loops,
            ids,
            on: self.on.clone(),
        })
    }
    fn with_drawn_on(&self, on: Option<DrawnOn>) -> Option<Self> {
        Some(Self {
            loops: self.loops.clone(),
            ids: self.ids.clone(),
            on,
        })
    }
    fn mint_step_ids(&mut self, mint: &mut crate::mint::Mint) -> Result<(), StepIdFault> {
        if self.holds_id_lists() {
            return Err(StepIdFault::Preminted);
        }
        let every_new: Vec<Vec<Option<StepId>>> = self
            .loops
            .iter()
            .map(|lp| vec![None; lp.authored_steps()])
            .collect();
        self.ids = mint.steps_of_insert(&every_new);
        Ok(())
    }
}

// ------------------------------------------------------------------
// Slot forms (the authored program and the stored one)
// ------------------------------------------------------------------

impl<S: crate::expr::Slot> ProgramTarget<S> {
    /// **This target in another slot form**: a point rewritten by `read`,
    /// a lone coordinate by `f`.
    ///
    /// # Errors
    ///
    /// The first refusal of `f` or `read`.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(PointArg, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<ProgramTarget<S2>, E> {
        Ok(match self {
            ProgramTarget::Point(p) => ProgramTarget::Point(read(PointArg::Target, p)?),
            ProgramTarget::Start => ProgramTarget::Start,
            ProgramTarget::StartArriving => ProgramTarget::StartArriving,
            ProgramTarget::OnTrace { face, crossing } => ProgramTarget::OnTrace {
                face: *face,
                crossing: *crossing,
            },
            ProgramTarget::AtX(x) => ProgramTarget::AtX(f(x)?),
            ProgramTarget::AtY(y) => ProgramTarget::AtY(f(y)?),
        })
    }
}

impl<S: crate::expr::Slot> ProgramDirection<S> {
    /// **This direction in another slot form**, `dx` first.
    ///
    /// # Errors
    ///
    /// `f`'s first.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<ProgramDirection<S2>, E> {
        Ok(match self {
            Self::Angle(a) => ProgramDirection::Angle(f(a)?),
            Self::Toward { dx, dy } => ProgramDirection::Toward {
                dx: f(dx)?,
                dy: f(dy)?,
            },
        })
    }
}

impl<S: crate::expr::Slot> ProgramDirectedTarget<S> {
    /// **This target in another slot form**, its point before its
    /// direction.
    ///
    /// # Errors
    ///
    /// `f`'s first.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(PointArg, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<ProgramDirectedTarget<S2>, E> {
        Ok(match self {
            Self::Point { p, dir } => ProgramDirectedTarget::Point {
                p: read(PointArg::Target, p)?,
                dir: dir.try_map_slots(f)?,
            },
            Self::Start { dir } => ProgramDirectedTarget::Start {
                dir: dir.try_map_slots(f)?,
            },
            Self::StartArriving => ProgramDirectedTarget::StartArriving,
        })
    }
}

impl<S: crate::expr::Slot> ProgramArcData<S> {
    /// **This arc mode in another slot form**, its numbers through `f` and its
    /// points through `read`, in field order.
    ///
    /// # Errors
    ///
    /// The first refusal of `f` or `read`.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(PointArg, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<ProgramArcData<S2>, E> {
        Ok(match self {
            ProgramArcData::Radius { r, side } => ProgramArcData::Radius {
                r: f(r)?,
                side: *side,
            },
            ProgramArcData::Bulge { target, b } => ProgramArcData::Bulge {
                target: target.try_map_slots(f, read)?,
                b: f(b)?,
            },
            ProgramArcData::Via { q, target } => ProgramArcData::Via {
                q: read(PointArg::Via, q)?,
                target: target.try_map_slots(f, read)?,
            },
            ProgramArcData::Center { c, winding, target } => ProgramArcData::Center {
                c: read(PointArg::Center, c)?,
                winding: *winding,
                target: target.try_map_slots(f, read)?,
            },
            ProgramArcData::Sweep { r, side, angle } => ProgramArcData::Sweep {
                r: f(r)?,
                side: *side,
                angle: f(angle)?,
            },
            ProgramArcData::ArcLen { r, side, len } => ProgramArcData::ArcLen {
                r: f(r)?,
                side: *side,
                len: f(len)?,
            },
            ProgramArcData::End { target } => ProgramArcData::End {
                target: target.try_map_slots(f, read)?,
            },
        })
    }
}

impl<S: crate::expr::Slot> ProgramStep<S> {
    /// **This step in another slot form**, its numbers through `f` and its
    /// points through `read`, in field order.
    ///
    /// # Errors
    ///
    /// The first refusal of `f` or `read`.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(PointArg, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<ProgramStep<S2>, E> {
        use crate::node::map_array;
        Ok(match self {
            ProgramStep::Start(p) => ProgramStep::Start(read(PointArg::Point, p)?),
            ProgramStep::At(p) => ProgramStep::At(read(PointArg::Point, p)?),
            ProgramStep::Angle(a) => ProgramStep::Angle(f(a)?),
            ProgramStep::Toward { dx, dy } => ProgramStep::Toward {
                dx: f(dx)?,
                dy: f(dy)?,
            },
            ProgramStep::Tangent => ProgramStep::Tangent,
            ProgramStep::Cusp => ProgramStep::Cusp,
            ProgramStep::Turn(a) => ProgramStep::Turn(f(a)?),
            ProgramStep::Line(l) => ProgramStep::Line(f(l)?),
            ProgramStep::LineTo(t) => ProgramStep::LineTo(t.try_map_slots(f, read)?),
            ProgramStep::ArcTo(spec) => ProgramStep::ArcTo(spec.try_map_slots(f, read)?),
            ProgramStep::EllipseTo {
                c,
                along,
                factor,
                winding,
                target,
            } => ProgramStep::EllipseTo {
                c: read(PointArg::Center, c)?,
                along: map_array(along, f)?,
                factor: f(factor)?,
                winding: *winding,
                target: target.try_map_slots(f, read)?,
            },
            ProgramStep::ArcOnto(t) => ProgramStep::ArcOnto(t.try_map_slots(f, read)?),
            ProgramStep::Fillet(r) => ProgramStep::Fillet(f(r)?),
            ProgramStep::FilletArc { radius, spec } => ProgramStep::FilletArc {
                radius: f(radius)?,
                spec: spec.try_map_slots(f, &mut |arg, p| read(arg.of_spec(true), p))?,
            },
            ProgramStep::ArcFillet { spec, radius } => ProgramStep::ArcFillet {
                spec: spec.try_map_slots(f, read)?,
                radius: f(radius)?,
            },
            ProgramStep::ArcFilletArc {
                spec,
                radius,
                spec2,
            } => ProgramStep::ArcFilletArc {
                spec: spec.try_map_slots(f, read)?,
                radius: f(radius)?,
                spec2: spec2.try_map_slots(f, &mut |arg, p| read(arg.of_spec(true), p))?,
            },
            ProgramStep::FarEndTo(p) => ProgramStep::FarEndTo(read(PointArg::Point, p)?),
            ProgramStep::CloseTo => ProgramStep::CloseTo,
            ProgramStep::AlongTrace { sense } => ProgramStep::AlongTrace { sense: *sense },
        })
    }
}

impl<S: crate::expr::Slot> LoopProgram<S> {
    /// **This loop in another slot form**, step by step: `read` is handed
    /// each point's step.
    ///
    /// # Errors
    ///
    /// The first refusal of `f` or `read`.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(u32, PointArg, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<LoopProgram<S2>, E> {
        use crate::node::map_array;
        Ok(match self {
            LoopProgram::Chain(steps) => LoopProgram::Chain(
                steps
                    .iter()
                    .enumerate()
                    .map(|(i, step)| {
                        let at = program_index(i);
                        step.try_map_slots(f, &mut |arg, point| read(at, arg, point))
                    })
                    .collect::<Result<_, E>>()?,
            ),
            LoopProgram::Circle { centre, radius } => LoopProgram::Circle {
                centre: read(0, PointArg::Center, centre)?,
                radius: f(radius)?,
            },
            LoopProgram::CircleSplit {
                centre,
                radius,
                n,
                phase,
            } => LoopProgram::CircleSplit {
                centre: read(0, PointArg::Center, centre)?,
                radius: f(radius)?,
                n: *n,
                phase: f(phase)?,
            },
            LoopProgram::Ellipse {
                centre,
                along,
                a,
                b,
            } => LoopProgram::Ellipse {
                centre: read(0, PointArg::Center, centre)?,
                along: map_array(along, f)?,
                a: f(a)?,
                b: f(b)?,
            },
            LoopProgram::Rectangle {
                centre,
                width,
                height,
            } => LoopProgram::Rectangle {
                centre: read(0, PointArg::Center, centre)?,
                width: f(width)?,
                height: f(height)?,
            },
        })
    }
}

impl<S: crate::expr::Slot> ProfileProgram<S> {
    /// **Every step of this program kept where it is**: the `ids` of a
    /// [`crate::DocEdit::SetProgram`] that keeps each step in its own
    /// place — per loop, per step, `Some` of the step's id. A reshaping
    /// that adds or drops steps starts from it and edits the lists.
    #[must_use]
    pub fn kept_in_place(&self) -> Vec<Vec<Option<StepId>>> {
        self.ids
            .iter()
            .map(|ids| ids.iter().copied().map(Some).collect())
            .collect()
    }

    /// **This program in another slot form**: its reads through `read`
    /// (handed each seat), its loops through `f` loop by loop, its step
    /// ids kept.
    ///
    /// # Errors
    ///
    /// The first refusal of `read` or `f`.
    #[allow(clippy::type_complexity)]
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut dyn FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<ProfileProgram<S2>, E> {
        let on = self.on.as_ref().map(|on| on.try_map(read)).transpose()?;
        Ok(ProfileProgram {
            loops: self
                .loops
                .iter()
                .enumerate()
                .map(|(li, lp)| lp.try_map_slots(li, f, &mut |seat, r| read(seat, r)))
                .collect::<Result<_, E>>()?,
            ids: self.ids.clone(),
            on,
        })
    }
}

/// **Why a program's step ids were refused** at an edit door or the
/// load door (`names/README.md`, "N1, the profile pieces").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepIdFault {
    /// A program entering the document by `InsertNode` already carries
    /// ids: they are minted by the door, never supplied.
    Preminted,
    /// The ids carry a different number of lists than the program has
    /// loops: one list per loop.
    LoopCount {
        /// How many loops the program has.
        loops: usize,
        /// How many lists were given.
        given: usize,
    },
    /// One loop's list is not one id per authored step.
    Shape {
        /// The loop whose list is the wrong length.
        loop_: u32,
        /// How many the program authors there.
        authored: usize,
        /// How many ids were given.
        given: usize,
    },
    /// A kept id `SetProgram` was given is not a step of the program
    /// the node holds.
    NotThisProfiles {
        /// The id.
        step: StepId,
    },
    /// One id stands for two steps.
    Repeated {
        /// The id.
        step: StepId,
    },
    /// An id the document's mint log does not hold — one the document
    /// never minted.
    NotMinted {
        /// The id.
        step: StepId,
    },
}

impl crate::Say for StepIdFault {
    fn say(&self, f: &mut crate::Sentence, _by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Preminted => f.write_str(
                "the program already carries step ids; a program entering the document carries \
                 none, and the insert mints them",
            ),
            Self::LoopCount { loops, given } => write!(
                f,
                "the program has {loops} loops but {given} lists of step ids were given; the ids \
                 carry one list per loop"
            ),
            Self::Shape {
                loop_,
                authored,
                given,
            } => write!(
                f,
                "loop {loop_} authors {authored} steps but {given} step ids were given; the ids \
                 carry one list per loop and one id per authored step"
            ),
            Self::NotThisProfiles { step } => say!(
                f,
                crate::ByTag::Step(*step),
                " is not a step of the program this node holds, so there is nothing for its id \
                 to keep; a new step carries no id"
            ),
            Self::Repeated { step } => {
                say!(f, crate::ByTag::Step(*step), "'s id stands for two steps")
            }
            Self::NotMinted { step } => say!(
                f,
                crate::ByTag::Step(*step),
                "'s id is not in the document's mint log, so the document never minted it"
            ),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for StepIdFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for StepIdFault {}

// ------------------------------------------------------------------
// Authoring helpers (VQ5: builder sugar expands AT AUTHORING into core
// steps — LineTo-class chains sharing Expr subtrees; nothing here adds
// program vocabulary)
// ------------------------------------------------------------------

/// A Length literal (canonical meters), for the literal-authoring
/// helpers below.
fn len_lit(v: f64) -> Result<Formula, DimensionError> {
    Formula::literal(v, Dimension::Length)
}

/// An Angle literal (canonical radians).
fn ang_lit(v: f64) -> Result<Formula, DimensionError> {
    Formula::literal(v, Dimension::Angle)
}

/// A dimensionless literal — bulges and director components.
fn scalar_lit(v: f64) -> Result<Formula, DimensionError> {
    Formula::literal(v, Dimension::Scalar)
}

/// A literal point.
fn pt_lit(p: &Point2<f64>) -> Result<crate::Operand, DimensionError> {
    Ok([len_lit(p.x)?, len_lit(p.y)?].into())
}

/// A recorded target, lifted.
fn target_lit(t: &Target<f64>) -> Result<ProgramTarget<Formula>, DimensionError> {
    Ok(match t {
        Target::Point(p) => ProgramTarget::Point(pt_lit(p)?),
        Target::Start => ProgramTarget::Start,
        Target::StartArriving => ProgramTarget::StartArriving,
    })
}

/// A recorded direction, lifted in the form it was recorded in.
fn direction_lit(
    dir: &profile::Direction<f64>,
) -> Result<ProgramDirection<Formula>, DimensionError> {
    Ok(match dir {
        profile::Direction::Angle(theta) => ProgramDirection::Angle(ang_lit(*theta)?),
        profile::Direction::Toward { dx, dy } => ProgramDirection::Toward {
            dx: scalar_lit(*dx)?,
            dy: scalar_lit(*dy)?,
        },
    })
}

/// A recorded `arc_onto` target, lifted.
fn directed_target_lit(
    t: &profile::DirectedTarget<f64>,
) -> Result<ProgramDirectedTarget<Formula>, DimensionError> {
    use profile::DirectedTarget;
    Ok(match t {
        DirectedTarget::Point { p, dir } => ProgramDirectedTarget::Point {
            p: pt_lit(p)?.into(),
            dir: direction_lit(dir)?,
        },
        DirectedTarget::Start { dir } => ProgramDirectedTarget::Start {
            dir: direction_lit(dir)?,
        },
        DirectedTarget::StartArriving => ProgramDirectedTarget::StartArriving,
    })
}

/// Why a recorded PATHS program could not be lifted
/// ([`LoopProgram::from_recorded`]) — and, in one arm, why a notation
/// could not be WRITTEN against the recording it describes
/// ([`RecordedNotation::set_after`], which refuses before any lift so
/// that the notation door and the lift speak one vocabulary rather
/// than two).
///
/// Every verb the transition table declares now has a document
/// spelling, so there is no vocabulary arm: `from_recorded` is
/// exhaustive on [`profile::Step`], and a verb the table gains breaks
/// this file at compile rather than reaching a typed refusal.
///
/// Two arms are unreachable through the authoring algebra — they
/// exist because the door takes a `&[Step<f64>]`, which a caller can
/// also hand-build. The two notation arms are reachable from any
/// caller, because a notation is written against a recording the door
/// does not make the caller hand over at the same time.
///
/// The arm the opening sentence names is
/// [`RecordedProgramError::NotationBeforeAnyStep`]: a recording with
/// no last step, refused where the notation is written.
///
/// **A variant added here breaks `crates/pncad-py/src/tags.rs`**, whose
/// tag map is an exhaustive match over this enum: the binding names
/// every refusal a caller can catch, so a new arm is a compile break
/// there until it has a word.
#[derive(Debug, Clone, PartialEq)]
pub enum RecordedProgramError {
    /// A literal argument the expression layer refused.
    Literal(DimensionError),
    /// A subdivision count too large for the program's `u32` field.
    /// Unreachable from `circle_split`, whose vertices would exhaust
    /// memory first.
    SubdivisionCount(usize),
    /// A complete-loop carrier step recorded inside a chain.
    /// Unreachable from the algebra: `circle` and `circle_split` are
    /// one-step programs that bind nothing and continue into nothing.
    CarrierInChain,
    /// A verb no document step holds yet ([`profile::Verb::is_offered`]).
    NoStepForVerb(profile::Verb),
    /// A [`RecordedNotation`] entry addresses an argument this
    /// recording has no expression at — a step past the program's end,
    /// or a role this verb does not carry.
    ///
    /// The notation is a caller's SECOND description of a recording, so
    /// it can disagree with the first. It refuses rather than being
    /// dropped: a unit silently discarded is the very erasure this door
    /// exists to stop, arriving one layer up.
    NotationOffProgram {
        /// The authored step index the entry named.
        step: u32,
        /// The argument role it named.
        arg: StepArg,
    },
    /// [`RecordedNotation::set_after`] was asked to write the notation
    /// of the last recorded step, and nothing has been recorded.
    ///
    /// The derived door names no index — that is the whole point of it
    /// — so this is not
    /// [`RecordedProgramError::NotationOffProgram`] at step 0: the
    /// caller wrote no step number for that arm to report back, and
    /// step 0 of a one-step recording whose verb lacks the role is a
    /// different mistake with a different recourse.
    NotationBeforeAnyStep {
        /// The argument role the entry named.
        arg: StepArg,
    },
}

impl From<DimensionError> for RecordedProgramError {
    fn from(err: DimensionError) -> Self {
        Self::Literal(err)
    }
}

impl core::fmt::Display for RecordedProgramError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Literal(err) => write!(f, "a recorded literal was refused: {err}"),
            Self::SubdivisionCount(n) => {
                write!(f, "the subdivision count {n} does not fit a u32")
            }
            Self::CarrierInChain => {
                write!(f, "a complete-loop carrier step appears inside a chain")
            }
            Self::NoStepForVerb(verb) => {
                write!(f, "a document has no step for the `{verb}` verb")
            }
            Self::NotationOffProgram { step, arg } => write!(
                f,
                "the notation names the {} of step {step}, which this recording has no argument at",
                arg.label()
            ),
            Self::NotationBeforeAnyStep { arg } => write!(
                f,
                "the notation names the {} of the step just recorded, and nothing has been \
                 recorded yet",
                arg.label()
            ),
        }
    }
}

impl core::error::Error for RecordedProgramError {}

/// **The notation a recorded PATHS program was authored in** — one
/// display unit per argument whose author wrote one, travelling beside
/// the recording to the door that lifts it.
///
/// # Why it travels beside the recording and not inside it
///
/// **A recorded value cannot carry its own unit, and the reason is a
/// type bound rather than a layering preference.** [`profile::Step`] is
/// `Step<T: Real>`, and `Real` is an ARITHMETIC bound — `Add + Sub +
/// Mul + Div + Neg`, `sqrt`, `pi` — because the same recording is
/// replayed at interval and derivative scalars, not only at `f64`. A
/// `(f64, UnitSym)` pair does not implement it, so pairing the unit
/// with the number inside a step does not compile; and widening the
/// step's own fields instead would put [`UnitSym`] inside `profile`,
/// which is what D6's first paragraph and G1 layering forbid. Either
/// way the recording holds bare numbers.
///
/// But a value crossing INTO a document carries the unit it was
/// written in, never a bare number (DESIGN.md D6 ¶2). The crossing is
/// [`LoopProgram::from_recorded_with_notation`], and this is what an
/// author hands it there.
///
/// # A whole notation, at the one crossing
///
/// The notation is handed over as a BATCH at the lift rather than
/// written argument by argument onto a lifted program, because an
/// entry can only be checked against the program it describes: a
/// per-argument door would have to be a second public mutation door
/// onto [`LoopProgram`]'s expressions, and would raise
/// [`RecordedProgramError::NotationOffProgram`] after the program a
/// caller already holds is minted rather than instead of minting it.
///
/// # The key is the document's own address
///
/// A unit is filed under (step, [`StepArg`]) — the pair
/// [`crate::SlotId::Profile`] addresses an expression by. So the
/// notation names an argument by its ROLE in the verb's own vocabulary,
/// never by a position in an argument list, and the lift applies it
/// through the same addressing the slot doors read; there is no second
/// table of which argument is which for the two to disagree about. A
/// recorded step keeps its index through the lift (a carrier form
/// authors one step, numbered 0), so the step a recording holds is the
/// step it addresses here.
///
/// **Which half of the address the author has to know.** The ROLE is
/// the verb's own vocabulary and a caller writing `line_to` knows it
/// wrote a target. The INDEX is a position in the recording, and a
/// caller who counts it is describing the recording a second time —
/// [`Self::set_after`] derives it from the recording instead, and
/// [`Self::set`] is for the callers whose index is already derived
/// from the program.
///
/// # A unit measures what its role holds
///
/// **Both doors refuse a unit whose quantity is not the dimension
/// [`StepArg::dimension`] requires**, at the door where the caller
/// writes it, so a lift can never meet a mismatched pairing. It is
/// one predicate asked in one place: [`Self::set`] asks
/// `UnitSym::checked_for` — the same predicate `Formula::literal_with_unit`
/// asks, asked here because a notation is written before any literal
/// exists to refuse it — and [`Self::set_after`] delegates to
/// [`Self::set`] once it has derived the index, so the two doors
/// cannot drift apart on what a role admits. They differ only in
/// their refusal vocabulary: `set` returns the [`DimensionError`]
/// itself and `set_after` the [`RecordedProgramError::Literal`]
/// carrying it, which is the vocabulary the lift speaks. A Scalar role — a
/// bulge, a director component — therefore admits only the
/// dimensionless row `quantity::ONE`, which is the notation every
/// Scalar literal carries already: a ratio names no unit, and this is
/// where that stops being a convention and becomes a refusal.
///
/// # It is not persisted
///
/// Nothing stores a `RecordedNotation`. It is consumed at the lift, and
/// what survives is the display unit on each literal, which round-trips
/// through save and load exactly as every literal's does. Two recordings
/// of one leg written in different units lift to `Expr::bit_eq`
/// programs and evaluate to one geometry — the unit is presentation
/// metadata (DESIGN.md D6), outside expression identity.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordedNotation {
    /// Ordered because the LIFT'S REFUSAL is order-dependent. The
    /// writes themselves commute — each entry has its own
    /// `(step, StepArg)` address and writes one argument — but a
    /// notation with two entries off the program stops at the first
    /// one, so an unordered map would name a different
    /// [`RecordedProgramError::NotationOffProgram`] run to run. Key
    /// order makes the sentence a caller reads a function of what they
    /// wrote.
    units: std::collections::BTreeMap<(u32, StepArg), UnitSym>,
}

impl RecordedNotation {
    /// No argument was written with a notation — the recording as the
    /// path algebra makes it, and what [`LoopProgram::from_recorded`]
    /// lifts.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records that the argument at (`step`, `arg`) was written in
    /// `unit`, replacing any notation already there.
    ///
    /// **The ADDRESSED door.** A hand-written `step` is the caller's
    /// SECOND description of the recording — the first being the
    /// recording itself — and the two can disagree. The lift catches a
    /// disagreement it can see
    /// ([`RecordedProgramError::NotationOffProgram`]), but an index
    /// that is off by one and lands on a step carrying the SAME role
    /// puts the unit on a different argument and is accepted.
    /// [`RecordedNotation::set_after`] is the door that cannot
    /// miscount: it derives the index from the recording. Write this
    /// one where the index is DERIVED from the program rather than
    /// counted — the viewer's sketch notation walks
    /// [`LoopProgram::step_args`] and addresses what that walk hands
    /// it.
    ///
    /// # Errors
    ///
    /// [`DimensionError::DisplayUnitMismatch`] when the unit's quantity
    /// is not the dimension the role holds (a `mm` on a bulge).
    pub fn set(
        &mut self,
        step: u32,
        arg: StepArg,
        unit: quantity::UnitDef,
    ) -> Result<(), DimensionError> {
        // The one predicate, asked once for both doors (see the type's
        // "A unit measures what its role holds").
        let sym = UnitSym::checked_for(arg.dimension(), unit)?;
        self.units.insert((step, arg), sym);
        Ok(())
    }

    /// Records that `arg` of the LAST step in `recorded` was written
    /// in `unit`, replacing any notation already there.
    ///
    /// **The derived door.** The index is `recorded.len() - 1` and
    /// never a number the caller wrote, so the leg a notation lands on
    /// is the leg the author had just recorded when they wrote it:
    ///
    /// ```ignore
    /// let path = path.line_to(p1, t)?;
    /// n.set_after(path.recorded(), PointArg::Target.x(), MM.def())?;
    /// ```
    ///
    /// Every verb records exactly one step
    /// (`profile::PartialPath::recorded`), binders included, so "the
    /// last recorded step" is the verb just called — after `fillet(r)`
    /// it is that binder, whose radius is
    /// [`StepArg::Radius`]. A recorded step keeps its index through
    /// the lift, so `recorded.len() - 1` IS the `step` half of the
    /// address [`RecordedNotation::set`] takes.
    ///
    /// **Two moments, two spellings of the recording.** MID-CHAIN it
    /// is `recorded()`, which every path state that holds the core
    /// answers — the partial path and each arrival builder a verb
    /// hands back — so the door is reachable wherever an author has
    /// just recorded. AFTER THE CLOSER the chain is a
    /// `profile::ClosedLoop` and the recording is its public
    /// `program` field, which addresses the closing step. The two are
    /// the same slice at the same index; which one a caller writes is
    /// decided by which value they are holding.
    ///
    /// This closes the miscount, not the misnaming: a role the last
    /// step does not carry is still the lift's
    /// [`RecordedProgramError::NotationOffProgram`], now with the
    /// index certainly the author's own leg.
    ///
    /// # Errors
    ///
    /// [`RecordedProgramError::NotationBeforeAnyStep`] when `recorded`
    /// is empty — there is no last step to write against — and
    /// [`RecordedProgramError::Literal`] carrying
    /// [`DimensionError::DisplayUnitMismatch`] when the unit's
    /// quantity is not the dimension the role holds, which is
    /// [`RecordedNotation::set`]'s refusal in the vocabulary the lift
    /// speaks.
    pub fn set_after(
        &mut self,
        recorded: &[Step<f64>],
        arg: StepArg,
        unit: quantity::UnitDef,
    ) -> Result<(), RecordedProgramError> {
        let Some(last) = recorded.len().checked_sub(1) else {
            return Err(RecordedProgramError::NotationBeforeAnyStep { arg });
        };
        self.set(program_index(last), arg, unit)?;
        Ok(())
    }

    /// The notation recorded for one argument, if its author wrote one.
    #[must_use]
    pub fn get(&self, step: u32, arg: StepArg) -> Option<quantity::UnitDef> {
        self.units.get(&(step, arg)).map(|sym| sym.def())
    }

    /// Whether no argument was written with a notation — the state
    /// [`LoopProgram::from_recorded`] lifts under.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.units.is_empty()
    }

    /// How many arguments were written with a notation.
    #[must_use]
    pub fn len(&self) -> usize {
        self.units.len()
    }
}

/// A recorded arc spec at literal arguments.
fn spec_lit(spec: &profile::ArcData<f64>) -> Result<ProgramArcData<Formula>, RecordedProgramError> {
    Ok(match spec {
        profile::ArcData::Radius { r, side } => ProgramArcData::Radius {
            r: len_lit(*r)?,
            side: *side,
        },
        profile::ArcData::Bulge { target, b } => ProgramArcData::Bulge {
            target: target_lit(target)?,
            b: scalar_lit(*b)?,
        },
        profile::ArcData::Via { q, target } => ProgramArcData::Via {
            q: pt_lit(q)?,
            target: target_lit(target)?,
        },
        profile::ArcData::Center { c, winding, target } => ProgramArcData::Center {
            c: pt_lit(c)?,
            winding: *winding,
            target: target_lit(target)?,
        },
        profile::ArcData::Sweep { r, side, angle } => ProgramArcData::Sweep {
            r: len_lit(*r)?,
            side: *side,
            angle: ang_lit(*angle)?,
        },
        profile::ArcData::ArcLen { r, side, len } => ProgramArcData::ArcLen {
            r: len_lit(*r)?,
            side: *side,
            len: len_lit(*len)?,
        },
        profile::ArcData::End { target } => ProgramArcData::End {
            target: target_lit(target)?,
        },
    })
}

impl LoopProgram<Formula> {
    /// A polygon over EXPRESSION corners: `Start(p0)`, `LineTo(p1)`, …,
    /// `LineTo(Start)` — the VQ5 expansion of the polygon builder, at
    /// arbitrary points, so a document whose corners are driven by
    /// document parameters reaches the builder rather than spelling
    /// the expansion out.
    ///
    /// Infallible: every coordinate is already an [`Expr`](crate::expr::Expr), so there
    /// is no literal left to refuse.
    ///
    /// This is the ONE expansion. [`LoopProgram::polygon`] is this
    /// door at literal corners, so the two spellings of a polygon
    /// cannot drift apart.
    pub fn polygon_expr(points: impl IntoIterator<Item = [Formula; 2]>) -> Self {
        let mut steps = Vec::new();
        for (i, p) in points.into_iter().map(crate::Operand::from).enumerate() {
            steps.push(if i == 0 {
                ProgramStep::Start(p)
            } else {
                ProgramStep::LineTo(ProgramTarget::Point(p))
            });
        }
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
        LoopProgram::Chain(steps)
    }

    /// A literal polygon — [`LoopProgram::polygon_expr`] at literal
    /// corners (corpus/fixture authoring).
    ///
    /// # Errors
    ///
    /// A non-finite coordinate (the literal door's refusal).
    pub fn polygon(points: impl IntoIterator<Item = (f64, f64)>) -> Result<Self, DimensionError> {
        let corners = points
            .into_iter()
            .map(|(x, y)| Ok([len_lit(x)?, len_lit(y)?]))
            .collect::<Result<Vec<_>, DimensionError>>()?;
        Ok(Self::polygon_expr(corners))
    }

    /// Lift a RECORDED PATHS program to its document form — the
    /// inverse of [`LoopProgram::resolve`] at literal arguments.
    ///
    /// A `ClosedLoop`'s `program` is the verbs the author wrote, with
    /// the arguments they wrote (`profile::Step` stores authored data
    /// only — nothing derived), so this is a verb-for-verb,
    /// argument-for-argument re-spelling into the Expr-bearing
    /// vocabulary, never a second lowering: the via point, the centre
    /// and the winding ride through untouched and the bulge is derived
    /// again at replay. Dimensions come from V2's table (coordinates,
    /// lengths and radii `Length`; angle, turn and phase `Angle`;
    /// bulge and director components `Scalar`).
    ///
    /// This is the seam between the two authoring surfaces: it is what
    /// lets a chain written in the PATHS algebra become a
    /// [`ProfileProgram`] node, in either host language. Parametric
    /// authors still write the steps with their own `Expr`s — a
    /// recorded program is literal by construction.
    ///
    /// **Every literal here is written in the canonical unit**, because
    /// that is all a recording says: a `Step<f64>` is metres and
    /// radians. Where the author wrote a notation down,
    /// [`LoopProgram::from_recorded_with_notation`] is the door that
    /// carries it across, and this one is that door at no notation.
    ///
    /// The chain-vs-carrier distinction is the enum, so the one-step
    /// complete-loop forms land in their own arms.
    ///
    /// # Errors
    ///
    /// [`RecordedProgramError`] — a refused literal, or (only from a
    /// hand-built slice) a count that overflows `u32` or a carrier
    /// step inside a chain.
    pub fn from_recorded(steps: &[Step<f64>]) -> Result<Self, RecordedProgramError> {
        if let [Step::Circle { centre, radius }] = steps {
            return Ok(Self::Circle {
                centre: pt_lit(centre)?,
                radius: len_lit(*radius)?,
            });
        }
        if let [
            Step::CircleSplit {
                centre,
                radius,
                n,
                phase,
            },
        ] = steps
        {
            return Ok(Self::CircleSplit {
                centre: pt_lit(centre)?,
                radius: len_lit(*radius)?,
                n: u32::try_from(*n).map_err(|_| RecordedProgramError::SubdivisionCount(*n))?,
                phase: ang_lit(*phase)?,
            });
        }
        if let [
            Step::Ellipse {
                centre,
                along,
                a,
                b,
            },
        ] = steps
        {
            return Ok(Self::Ellipse {
                centre: pt_lit(centre)?,
                along: [scalar_lit(along.x)?, scalar_lit(along.y)?],
                a: len_lit(*a)?,
                b: len_lit(*b)?,
            });
        }
        if let [
            Step::Rectangle {
                centre,
                width,
                height,
            },
        ] = steps
        {
            return Ok(Self::Rectangle {
                centre: pt_lit(centre)?,
                width: len_lit(*width)?,
                height: len_lit(*height)?,
            });
        }

        let mut out = Vec::with_capacity(steps.len());
        for step in steps {
            out.push(match step {
                Step::Start(p) => ProgramStep::Start(pt_lit(p)?),
                Step::At(p) => ProgramStep::At(pt_lit(p)?),
                Step::Angle(theta) => ProgramStep::Angle(ang_lit(*theta)?),
                Step::Toward { dx, dy } => ProgramStep::Toward {
                    dx: scalar_lit(*dx)?,
                    dy: scalar_lit(*dy)?,
                },
                Step::Tangent => ProgramStep::Tangent,
                Step::Cusp => ProgramStep::Cusp,
                Step::Turn(delta) => ProgramStep::Turn(ang_lit(*delta)?),
                Step::Line(len) => ProgramStep::Line(len_lit(*len)?),
                Step::LineTo(t) => ProgramStep::LineTo(target_lit(t)?),
                Step::LineToCoordinate { axis, at } => {
                    let at = len_lit(*at)?;
                    ProgramStep::LineTo(match axis {
                        profile::CoordinateAxis::X => ProgramTarget::AtX(at),
                        profile::CoordinateAxis::Y => ProgramTarget::AtY(at),
                    })
                }
                Step::ArcTo(spec) => ProgramStep::ArcTo(spec_lit(spec)?),
                Step::EllipseTo {
                    c,
                    along,
                    factor,
                    winding,
                    target,
                } => ProgramStep::EllipseTo {
                    c: pt_lit(c)?,
                    along: [scalar_lit(along.x)?, scalar_lit(along.y)?],
                    factor: scalar_lit(*factor)?,
                    winding: *winding,
                    target: target_lit(target)?,
                },
                Step::ArcOnto(t) => ProgramStep::ArcOnto(directed_target_lit(t)?),
                Step::Fillet { radius } => ProgramStep::Fillet(len_lit(*radius)?),
                Step::FilletArc { radius, spec } => ProgramStep::FilletArc {
                    radius: len_lit(*radius)?,
                    spec: spec_lit(spec)?,
                },
                Step::ArcFillet { spec, radius } => ProgramStep::ArcFillet {
                    spec: spec_lit(spec)?,
                    radius: len_lit(*radius)?,
                },
                Step::ArcFilletArc {
                    spec,
                    radius,
                    spec2,
                } => ProgramStep::ArcFilletArc {
                    spec: spec_lit(spec)?,
                    radius: len_lit(*radius)?,
                    spec2: spec_lit(spec2)?,
                },
                Step::FilletOne(_) => {
                    return Err(RecordedProgramError::NoStepForVerb(step.verb()));
                }
                Step::FarEndTo(p) => ProgramStep::FarEndTo(pt_lit(p)?),
                Step::CloseTo => ProgramStep::CloseTo,
                Step::Circle { .. }
                | Step::CircleSplit { .. }
                | Step::Ellipse { .. }
                | Step::Rectangle { .. } => {
                    return Err(RecordedProgramError::CarrierInChain);
                }
            });
        }
        Ok(Self::Chain(out))
    }

    /// [`LoopProgram::from_recorded`] for a recording whose author
    /// wrote the notation down.
    ///
    /// This is the crossing D6 names: a value entering a document
    /// carries the unit it was written in. The recorded `f64`s are
    /// canonical metres and radians and stay so — the notation is
    /// presentation metadata, so the two programs a caller gets from
    /// `25 mm` and `0.025 m` hold the same bits and differ only in what
    /// they say they were written in.
    ///
    /// Each entry is applied through this type's own role table, the
    /// addressing `SlotId::Profile` reads, so an argument whose author
    /// wrote a unit is minted with it and every other argument is the
    /// literal [`LoopProgram::from_recorded`] mints. An EMPTY notation
    /// therefore returns that door's answer unchanged, argument for
    /// argument and bit for bit, which is what lets the two doors be
    /// one door with a default.
    ///
    /// # Errors
    ///
    /// Everything [`LoopProgram::from_recorded`] refuses, plus
    /// [`RecordedProgramError::NotationOffProgram`] for an entry
    /// addressing an argument this recording has none of.
    pub fn from_recorded_with_notation(
        steps: &[Step<f64>],
        notation: &RecordedNotation,
    ) -> Result<Self, RecordedProgramError> {
        let mut program = Self::from_recorded(steps)?;
        for (&(step, arg), sym) in &notation.units {
            let Some(slot) = find_row(program.rows_mut(), (step, arg)) else {
                return Err(RecordedProgramError::NotationOffProgram { step, arg });
            };
            // D2 addendum row 4. A recorded program is literal by
            // construction: every argument of the program this line
            // reads was minted by `from_recorded` through
            // `Formula::literal`. So a non-literal here is a kernel bug
            // rather than a caller's input, and a typed refusal would
            // be a guard for a state the construction excludes.
            let Some(value) = slot.literal_value() else {
                unreachable!(
                    "the {} of step {step} is not a literal, yet `from_recorded` minted every \
                     argument of this program through `Formula::literal`",
                    arg.label()
                )
            };
            *slot = Formula::literal_with_unit(value, arg.dimension(), sym.def())?;
        }
        Ok(program)
    }

    /// A literal circle loop.
    ///
    /// # The struct literal is the parametric door
    ///
    /// There is no `circle_expr` twin of
    /// [`LoopProgram::polygon_expr`], and that is the design rather
    /// than an omission. `polygon` EXPANDS — one authoring call
    /// becomes a chain of steps — so the expansion needs exactly one
    /// home, and the literal door reaches it by delegating to the
    /// expression door. `Circle` expands into nothing: it is a struct
    /// variant whose two fields are the whole program, so an author
    /// holding [`Expr`](crate::expr::Expr) arguments writes
    /// `LoopProgram::Circle { centre, radius }` (and
    /// `LoopProgram::CircleSplit { .. }`) directly. That literal IS
    /// the parametric door. A constructor over it would be a third
    /// spelling of the variant with nothing behind it to keep in
    /// step.
    ///
    /// # The literal author keeps both of this door's guarantees
    ///
    /// This door is not the check its `Result` makes it look like, so
    /// writing the variant out gives nothing up:
    ///
    /// - FINITENESS belongs to [`crate::Formula::literal`], which is the only
    ///   way to mint a literal expression at all and refuses a
    ///   non-finite value there. That refusal is the sole error this
    ///   constructor can return.
    /// - DIMENSION belongs to the document. This door only PICKS
    ///   `Length` for the centre and radius (and `Angle` for
    ///   [`LoopProgram::circle_split`]'s phase), so the picks agree
    ///   with the roles by construction. An author supplying
    ///   expressions picks instead, and `apply` checks the pick: every
    ///   slot of an entering node is walked, the role's required
    ///   dimension ([`StepArg::dimension`], reached through
    ///   [`SlotId::dimension`]) against the expression's, and a
    ///   disagreement refuses as `EditError::SlotDimensionMismatch`
    ///   before the program joins the document. The same walk runs on
    ///   every slot write and on a parameter redeclaration, so there
    ///   is no later window in which a document's role can hold the
    ///   wrong dimension. It is the DOCUMENT's door, though: a program
    ///   built and replayed without entering one — a viewer preview —
    ///   never reaches it, and such a builder assigns the dimensions
    ///   itself exactly as this constructor does.
    ///
    /// # Errors
    ///
    /// A non-finite argument.
    pub fn circle(cx: f64, cy: f64, r: f64) -> Result<Self, DimensionError> {
        Ok(LoopProgram::Circle {
            centre: [len_lit(cx)?, len_lit(cy)?].into(),
            radius: len_lit(r)?,
        })
    }

    /// A literal declared-subdivision circle loop.
    ///
    /// Parametric authors write the `CircleSplit` variant out; see
    /// [`LoopProgram::circle`] for why there is no expression door
    /// here and where an expression's dimension is checked instead.
    ///
    /// # Errors
    ///
    /// A non-finite argument.
    pub fn circle_split(
        cx: f64,
        cy: f64,
        r: f64,
        n: u32,
        phase: f64,
    ) -> Result<Self, DimensionError> {
        Ok(LoopProgram::CircleSplit {
            centre: [len_lit(cx)?, len_lit(cy)?].into(),
            radius: len_lit(r)?,
            n,
            phase: Formula::literal(phase, Dimension::Angle)?,
        })
    }

    /// A literal whole-ellipse loop about `(cx, cy)`: its semi-axis `a`
    /// along `(dx, dy)`, of which only the ratio is read, and `b` across
    /// it, all stored as written.
    ///
    /// Parametric authors write the `Ellipse` variant out; see
    /// [`LoopProgram::circle`] for why there is no expression door
    /// here and where an expression's dimension is checked instead.
    ///
    /// # Errors
    ///
    /// A non-finite argument.
    pub fn ellipse(
        [cx, cy]: [f64; 2],
        [dx, dy]: [f64; 2],
        a: f64,
        b: f64,
    ) -> Result<Self, DimensionError> {
        Ok(LoopProgram::Ellipse {
            centre: [len_lit(cx)?, len_lit(cy)?].into(),
            along: [scalar_lit(dx)?, scalar_lit(dy)?],
            a: len_lit(a)?,
            b: len_lit(b)?,
        })
    }

    /// A literal rectangle loop: the axis-aligned rectangle of `width`
    /// by `height` centred on `(cx, cy)`, stored as written.
    ///
    /// Parametric authors write the `Rectangle` variant out; see
    /// [`LoopProgram::circle`] for why there is no expression door
    /// here and where an expression's dimension is checked instead.
    ///
    /// # Errors
    ///
    /// A non-finite argument.
    pub fn rectangle(cx: f64, cy: f64, width: f64, height: f64) -> Result<Self, DimensionError> {
        Ok(LoopProgram::Rectangle {
            centre: [len_lit(cx)?, len_lit(cy)?].into(),
            width: len_lit(width)?,
            height: len_lit(height)?,
        })
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod partition_tests {
    use super::{ProfilePayload, ProfileProgram};
    use crate::names::{ProfileEdgeRef, Referent};

    /// **A partition holds a piece only with its member**: the piece a
    /// structure draws outside any block, given a member, is another
    /// piece, and neither it nor its start is one the partition holds.
    #[test]
    fn a_partition_holds_a_piece_only_with_its_member() {
        let mut doc = crate::ProfileDoc::empty_derived("partition", geom_core::Tol::witness());
        let rectangle = super::LoopProgram::rectangle(0.0, 0.0, 2.0, 1.0).expect("a rectangle");
        let mut program = ProfileProgram {
            loops: vec![crate::test_support::stored_loop(&mut doc, &rectangle).into()],
            ids: Vec::new(),
            on: None,
        };
        program
            .mint_step_ids(&mut crate::mint::Mint::empty())
            .expect("a fresh program mints");
        let partition = program.partition().expect("a rectangle draws");
        let Some(ProfileEdgeRef::Piece { step, role, member }) =
            partition.pieces.iter().next().cloned()
        else {
            unreachable!("a rectangle draws authored pieces")
        };
        assert!(member.is_empty(), "outside any block, no member");
        let drawn = ProfileEdgeRef::Piece { step, role, member };
        assert!(partition.denotes(&Referent::Piece(drawn.clone())));
        assert!(partition.denotes(&Referent::Corner(drawn.start().expect("a drawn piece"))));
        let other = ProfileEdgeRef::Piece {
            step,
            role,
            member: vec![(crate::VarId::new(1, 9), 0)],
        };
        assert!(
            !partition.denotes(&Referent::Piece(other.clone())),
            "a member's piece is not the piece outside the block"
        );
        assert!(
            !partition.denotes(&Referent::Corner(other.start().expect("a drawn piece"))),
            "nor its start the corner"
        );
    }

    /// **A face's loop that the lane reads apart from the first pass
    /// refuses**: other sides, or the same in another order. The passes
    /// read one structure of one document's bodies, so no document is known
    /// to make them differ, and the maps are written here.
    #[test]
    fn a_loop_of_a_face_read_apart_by_the_two_passes_refuses() {
        use crate::face_loop::{FaceLoopFault, FaceLoopKind, FaceSide};
        use crate::names::{CapEnd, EntityKind, ProfileVertexRef, StableName};
        let step = crate::StepId::new(0, 1);
        let line = |end| -> crate::names::NameRef {
            StableName {
                kind: EntityKind::Edge,
                node: crate::RecipeNodeId::new(0, 1),
                path: vec![crate::test_support::synthetic_cap(end)],
            }
            .into()
        };
        let side = |of: CapEnd, before: CapEnd| {
            let edge = ProfileEdgeRef::Edge {
                step,
                edge: line(of),
            };
            Some(FaceSide {
                edge: edge.clone(),
                corner: ProfileVertexRef::Between {
                    step,
                    from: line(before),
                    to: line(of),
                },
                of: vec![edge],
            })
        };
        let (a, b) = (
            side(CapEnd::Start, CapEnd::End),
            side(CapEnd::End, CapEnd::Start),
        );
        let program = ProfileProgram {
            loops: vec![
                super::LoopEntry::OfFace(crate::FaceLoop::Outline),
                super::LoopEntry::OfFace(crate::FaceLoop::Outline),
            ],
            ids: Vec::new(),
            on: None,
        };
        let map = |sides: Vec<Option<FaceSide>>| {
            let n = sides.len();
            let mut at = super::WrittenAt::once(vec![1, 1], &[1, 1]);
            for (lp, sides) in at.loops.iter_mut().zip([vec![a.clone()], sides]) {
                lp.sides = sides;
            }
            at.loops[1].steps = vec![0; n];
            at
        };
        let first = map(vec![a.clone(), b.clone()]);
        assert_eq!(program.face_loop_walked_apart(&first, &first), None);
        for lane in [vec![b.clone(), a.clone()], vec![a.clone()], vec![b, None]] {
            let refusal = program
                .face_loop_walked_apart(&first, &map(lane))
                .expect("the lane reads another loop");
            assert_eq!(
                (refusal.loop_, refusal.of, refusal.fault),
                (1, FaceLoopKind::Outline, FaceLoopFault::AnotherWalk)
            );
        }
    }
}
