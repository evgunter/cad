//! **The profile-authoring vocabulary**: what the profile editor
//! holds of a profile's loops, and what that would draw.
//!
//! # Why this is not in `session`
//!
//! The PATHS algebra's whole verb set is not a handful of fields — it is a vocabulary, with a
//! lowering, a replay and a flattener behind it — and `session.rs` is
//! already the crate's accretion case (issue #1386). So the
//! vocabulary lives here.
//!
//! # Plain numbers in, `Expr` slots out
//!
//! A step at plain numbers is `f64` in canonical units (metres,
//! radians): the kernel's own [`Step`], lowered by the document
//! layer's own lift ([`path_program`]), so there is no viewer spelling
//! of the verb vocabulary to fall behind it.
//!
//! # What is judged here, and what is not
//!
//! Only the literals and the program's shape: a non-finite field and a
//! complete-loop verb inside a chain refuse typed
//! ([`RecordedProgramError`], the lift's refusal).
//! Whether the verbs form a legal walk of the lattice, whether the
//! geometry closes, and whether the loops nest are all the profile
//! layer's questions, asked at replay — by the edit door on commit,
//! and by [`preview`] before it, which is the same ladder run for the
//! picture instead of for the verdict.
//!
//! **A fourth question is judged here and belongs to neither list:
//! whether a replayed loop can be DRAWN.** It is not the profile
//! layer's, because a loop can be a perfectly good profile and still
//! be a shape no point of which is a place — an arc whose radius or
//! centre is not a number, from a finite bulge near the bottom of the
//! exponent range or two vertices whose midpoint overflows; a vertex
//! the replay's own arithmetic put past the top of that range; a
//! point along an arc whose frame is finite and whose far side is
//! not. And it is not a literal's, because every literal involved
//! passed the literal door already. It is the flattener's, it is
//! answered by [`PreviewError::Unflattenable`], and it exists because
//! this module is the one place that turns a loop into coordinates.
//!
//! # What the document's profiles draw
//!
//! [`committed`] draws each profile of the landed evaluation: its
//! validated value, or for a profile that failed the loops the
//! evaluation kept beside its refusal (`Evaluation::written`), standing
//! in for it with the place its refusal names lit ([`StandIn`]). It
//! never replays a committed program itself: the editor's [`preview`]
//! is the one replay here, of what the editor holds, and the prefix of
//! a refused loop both draw is the profile layer's one answer
//! (`profile::path::prefix::Short`).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    DimensionError, Doc, Evaluation, Formula, LoopEntry, LoopProgram, Node, ProfileProgram,
    ProgramArcArrival, ProgramArcData, ProgramFilletTo, ProgramRounding, ProgramStep,
    ProgramTarget, RecipeNodeId, RecordedNotation, RecordedProgramError, SlotId, StepArg, StepId,
    StepShape, SweepMotion, TraceCrossing, TracePassage, TraceSense, ValuePayload, WrittenLoop,
    WrittenLoopFault, WrittenLoops, WrittenPlace, resolve_written_loops, shape_of_recorded,
};
use pncad::geom_core::{Point2, Point3, Tell, Tol, Vec2};
use pncad::profile::path::prefix::{Curved, Drawn, Short, leaving_arcs};
use pncad::profile::path::program::{
    FilletConstruction, replay_drawn_recording, replay_open_drawn_recording,
};
use pncad::profile::path::words::Order;
use pncad::profile::{
    ArcArrival, ArcData, ArcMode, ArcSide, ArcSweep, ConstructedProfile, CoordinateAxis,
    DirectedTarget, Direction, FilletFrom, FilletTo, FromForm, LineArrival, PathErrorKind,
    PathNoCornerReason, ProfileError, ReplayError, ReplayErrorKind, ReplayStructure, Rounding,
    SketchPlane, SpecForms, Step, Target, TargetKind, TipState, ToForm, Verb, arc_specs_at, replay,
    replay_open, replay_recording,
};
use pncad::quantity::UnitDef;

use crate::frame::Tone;
use crate::props::{Notation, WorkingNotation as _};

pub use pncad::profile::ReadAs;

/// **The steps `node` is written in**, and what they are read as; `None`
/// for a node that is written in none ([`Node::read_as`]): which
/// nodes the step editor holds.
#[must_use]
pub fn steps_of(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Option<(ReadAs, &ProfileProgram)> {
    let held = doc.node(node)?;
    match held {
        Node::Profile(program) | Node::Path(program) => Some((held.read_as()?, program)),
        _ => None,
    }
}

/// **[`steps_of`] as they were written** ([`written_program`]).
#[must_use]
pub fn written_steps_of(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Option<ProfileProgram<Formula>> {
    steps_of(doc, node).map(|(_, program)| written_program(doc, program))
}

/// **A step of `verb` with the editor's starting numbers** — what
/// a row becomes when its verb is picked.
///
/// The form offers [`Verb::ALL`], so a verb the transition table
/// gains reaches the menu by itself; this match is where it is given its
/// starting step.
///
/// **Millimetre-scale, never zero.** A leg of length zero and a
/// fillet of radius zero are both geometry refusals, so a fresh step
/// that carried them would put the form in a refusing state the
/// moment a verb was picked — which reads as the form rejecting the
/// verb rather than waiting for its number.
pub fn fresh_step(verb: Verb) -> Step<f64> {
    let target = fresh_target(TargetKind::Point);
    let arc = fresh_arc(ArcMode::Radius);
    match verb {
        Verb::Start => Step::Start(Point2::origin()),
        Verb::At => Step::At(Point2::origin()),
        Verb::Angle => Step::Angle(0.0),
        Verb::Toward => Step::Toward { dx: 1.0, dy: 0.0 },
        Verb::Tangent => Step::Tangent,
        Verb::Cusp => Step::Cusp,
        Verb::Turn => Step::Turn(0.0),
        Verb::Line => Step::Line(0.01),
        Verb::LineTo => Step::LineTo(target),
        Verb::LineToCoordinate => Step::LineToCoordinate {
            axis: CoordinateAxis::X,
            at: 0.01,
        },
        Verb::ArcTo => Step::ArcTo(arc),
        Verb::EllipseTo => Step::EllipseTo {
            c: Point2::origin(),
            along: Vec2::new(1.0, 0.0),
            factor: 2.0,
            winding: ArcSweep::Ccw,
            target,
        },
        Verb::ArcOnto => Step::ArcOnto(ending(target, fresh_direction())),
        Verb::Fillet => Step::Fillet { radius: 0.001 },
        Verb::FilletArc => Step::FilletArc {
            radius: 0.001,
            spec: arc,
        },
        Verb::ArcFillet => Step::ArcFillet {
            spec: arc,
            radius: 0.001,
        },
        Verb::ArcFilletArc => Step::ArcFilletArc {
            spec: arc,
            radius: 0.001,
            spec2: arc,
        },
        Verb::FilletOne => Step::FilletOne(Rounding::Lines {
            r: 0.001,
            to: LineArrival::EndsAt(DirectedTarget::Point {
                p: Point2::new(0.01, 0.01),
                dir: fresh_direction(),
            }),
        }),
        Verb::FarEndTo => Step::FarEndTo(Point2::new(0.01, 0.0)),
        Verb::CloseTo => Step::CloseTo,
        Verb::Circle => Step::Circle {
            centre: Point2::origin(),
            radius: 0.01,
        },
        Verb::CircleSplit => Step::CircleSplit {
            centre: Point2::origin(),
            radius: 0.01,
            n: 4,
            phase: 0.0,
        },
        Verb::Ellipse => Step::Ellipse {
            centre: Point2::origin(),
            along: Vec2::new(1.0, 0.0),
            a: 0.01,
            b: 0.005,
        },
        Verb::Rectangle => Step::Rectangle {
            centre: Point2::origin(),
            width: 0.02,
            height: 0.01,
        },
    }
}

/// **The arguments a step of this shape has**, by their roles.
pub(crate) fn step_args(step: &Step<f64>) -> Vec<StepArg> {
    HeldStep::fresh(*step, Notation::CANONICAL, &|_| None)
        .map(|held| held.args().into_iter().map(|(arg, _)| arg).collect())
        .unwrap_or_default()
}

/// **The arguments an arc spec has** as a step holds it: as the step's
/// first arc, or as the arrival of one that has two (`second`).
pub(crate) fn arc_args(spec: &ArcData<f64>, second: bool) -> Vec<StepArg> {
    let spec = *spec;
    step_args(&if second {
        Step::FilletArc { radius: 1.0, spec }
    } else {
        Step::ArcTo(spec)
    })
}

/// **The arguments a fillet has of the side it arrives on.**
pub(crate) fn fillet_to_args(to: FilletTo<f64>) -> Vec<StepArg> {
    let fillet = Rounding::between(FilletFrom::Ahead, 1.0, ArcSide::Left, to);
    let mut args = step_args(&Step::FilletOne(fillet));
    args.retain(|&arg| arg != StepArg::Radius);
    args
}

/// The bulge a fresh arc starts at.
const FRESH_BULGE: f64 = 0.5;

/// **An arc spec of `mode` with the form's starting numbers** —
/// millimetre-scale and never degenerate, for the reason
/// [`fresh_step`]'s are.
pub fn fresh_arc(mode: ArcMode) -> ArcData<f64> {
    let target = fresh_target(TargetKind::Point);
    match mode {
        ArcMode::Radius => ArcData::Radius {
            r: 0.01,
            side: ArcSide::Left,
        },
        ArcMode::Bulge => ArcData::Bulge {
            target,
            b: FRESH_BULGE,
        },
        ArcMode::Via => ArcData::Via {
            q: Point2::new(0.005, 0.005),
            target,
        },
        ArcMode::Center => ArcData::Center {
            c: Point2::origin(),
            winding: ArcSweep::Ccw,
            target,
        },
        ArcMode::Sweep => ArcData::Sweep {
            r: 0.01,
            side: ArcSide::Left,
            angle: core::f64::consts::FRAC_PI_2,
        },
        ArcMode::ArcLen => ArcData::ArcLen {
            r: 0.01,
            side: ArcSide::Left,
            len: 0.01,
        },
        ArcMode::End => ArcData::End { target },
    }
}

/// **A target of form `kind`**, for a target control switching form.
///
/// Every form is offered wherever a target is; inside an arc spec the
/// picker greys the forms that spec's dispatcher refuses at the tip
/// ([`SpecForms`]), and a tip the form cannot read leaves the replay
/// to refuse them typed.
pub fn fresh_target(kind: TargetKind) -> Target<f64> {
    match kind {
        TargetKind::Point => Target::Point(Point2::new(0.01, 0.0)),
        TargetKind::Start => Target::Start,
        TargetKind::StartArriving => Target::StartArriving,
    }
}

/// **The side of a fillet that arrives as `form` says**, with the form's
/// starting numbers, for a control switching it.
pub(crate) fn fresh_fillet_to(form: ToForm) -> FilletTo<f64> {
    let (p, dir) = (Point2::new(0.01, 0.01), fresh_direction());
    let end = |kind| match kind {
        TargetKind::Point => Target::Point(p),
        kind => fresh_target(kind),
    };
    match form {
        ToForm::Along => FilletTo::Line(LineArrival::Along { p, dir }),
        ToForm::EndsAt(kind) => FilletTo::Line(LineArrival::EndsAt(ending(end(kind), dir))),
        ToForm::Center(winding, kind) => FilletTo::Arc(ArcArrival::Center {
            c: Point2::new(0.0, 0.01),
            winding,
            target: end(kind),
        }),
        ToForm::Radius(side) => FilletTo::Arc(ArcArrival::Radius {
            r: 0.01,
            side,
            p,
            dir,
        }),
        ToForm::Via(kind) => FilletTo::Arc(ArcArrival::Via {
            q: Point2::new(0.0095, 0.003),
            end: ending(end(kind), dir),
        }),
    }
}

/// **The direction a fresh `arc onto` arrives along**: across the leg to
/// [`fresh_target`]'s point, so the arc bends.
pub(crate) fn fresh_direction() -> Direction<f64> {
    Direction::Angle(core::f64::consts::FRAC_PI_2)
}

/// **`dir` written in the other form**, the same direction. A component
/// that is nothing but an angle's rounding is written as zero.
pub(crate) fn in_the_other_form(dir: Direction<f64>) -> Direction<f64> {
    match dir {
        Direction::Angle(theta) => {
            let (dy, dx) = pncad::geom_core::Real::sin_cos(theta);
            let whole = |c: f64| if c.abs() < 1.0e-15 { 0.0 } else { c };
            Direction::Toward {
                dx: whole(dx),
                dy: whole(dy),
            }
        }
        Direction::Toward { dx, dy } => {
            Direction::Angle(pncad::geom::Azimuth::of(dy, dx).near(0.0))
        }
    }
}

/// Where an `arc onto`'s target ends.
fn end_of(target: &DirectedTarget<f64>) -> Target<f64> {
    match *target {
        DirectedTarget::Point { p, .. } => Target::Point(p),
        DirectedTarget::Start { .. } => Target::Start,
        DirectedTarget::StartArriving => Target::StartArriving,
    }
}

/// An `arc onto`'s target ending at `end`, arrived at along `dir` where
/// `end` leaves that open.
fn ending(end: Target<f64>, dir: Direction<f64>) -> DirectedTarget<f64> {
    match end {
        Target::Point(p) => DirectedTarget::Point { p, dir },
        Target::Start => DirectedTarget::Start { dir },
        Target::StartArriving => DirectedTarget::StartArriving,
    }
}

/// **`target` ending at `end`**, along the direction it has, else a fresh
/// one.
pub(crate) fn re_ended(target: &DirectedTarget<f64>, end: Target<f64>) -> DirectedTarget<f64> {
    ending(end, target.dir().unwrap_or_else(fresh_direction))
}

/// **`notation` over every argument `program` holds** — each argument
/// recorded in the unit `notation` writes its dimension in (a length in
/// its length unit, an angle in its angle unit, a bulge or a director
/// component in the dimensionless row) — except where `noted` names the
/// unit the argument at `(step, arg)` is written in.
///
/// Asked of the PROGRAM, through its own argument enumeration, rather
/// than of the steps: which roles a step holds is the document layer's
/// table, and a second copy of it here is how a verb's radius would
/// come to be minted without its unit.
fn recorded_notation(
    notation: Notation,
    noted: &dyn Fn(u32, StepArg) -> Option<UnitDef>,
    program: &LoopProgram<Formula>,
) -> Result<RecordedNotation, DimensionError> {
    let mut recorded = RecordedNotation::new();
    for (step, arg) in program.step_args() {
        if let Some(unit) = noted(step, arg) {
            recorded.set(step, arg, unit)?;
            continue;
        }
        if let Some(unit) = notation.unit(arg.dimension()) {
            recorded.set(step, arg, unit)?;
        }
    }
    Ok(recorded)
}

/// **A path lowered, its arguments written in units**: `noted` names
/// the unit the argument at `(step, arg)` is written in, and every
/// argument it names none for is written in `notation`. The edit door
/// writes a kept argument in the unit its slot is written in.
///
/// Through the document layer's own lift,
/// [`LoopProgram::from_recorded_with_notation`]; a template (`circle`,
/// `rectangle`) is one step and lowers as one.
///
/// # Errors
///
/// A non-finite field (the literal door's refusal), or a path that is
/// not a program's shape — a complete-loop verb (`circle`,
/// `circle_split`, `rectangle`) inside a chain. Degeneracy is NOT
/// judged here: it is a value, which the profile's evaluation refuses
/// typed.
pub fn path_program(
    steps: &[Step<f64>],
    notation: Notation,
    noted: &dyn Fn(u32, StepArg) -> Option<UnitDef>,
) -> Result<LoopProgram<Formula>, RecordedProgramError> {
    // Lifted once to learn which arguments the program holds, then
    // again with the notation written over them: the lift is the only
    // thing that knows the roles.
    let written = recorded_notation(notation, noted, &LoopProgram::from_recorded(steps)?)?;
    LoopProgram::from_recorded_with_notation(steps, &written)
}

/// **Whether two lists of loops author the same loops** — what a
/// frame asks to learn whether an edit drawn during it moved the
/// preview.
///
/// Asked of the canonical LOWERINGS rather than of the steps, because
/// the kernel's step types carry no `PartialEq` (comparing points is
/// the predicate layer's job, `geom_core::Point2` says), and the
/// lowering is what [`preview`] draws from anyway: two lists that
/// lower alike preview alike. A list that does not lower compares by
/// its refusal, which is also what the preview shows for it.
pub fn authors_same_loops(a: &[Vec<Step<f64>>], b: &[Vec<Step<f64>>]) -> bool {
    let lowered = |loops: &[Vec<Step<f64>>]| -> Result<Vec<_>, RecordedProgramError> {
        loops.iter().map(|steps| canonical(steps)).collect()
    };
    lowered(a) == lowered(b)
}

/// One loop lowered in the canonical notation: the lowering a preview
/// replays and a comparison compares, never one that is committed.
fn canonical(steps: &[Step<f64>]) -> Result<LoopProgram<Formula>, RecordedProgramError> {
    path_program(steps, Notation::CANONICAL, &|_, _| None)
}

// ------------------------------------------------------------------
// The edit door: a committed program into the editor, and back
// ------------------------------------------------------------------

/// **One step of a profile as the editor holds it**: the step as the
/// program writes it, each argument the formula it is written as — a
/// literal in the unit it was written in, or the expression that
/// drives it — held as an entry of one step, so a complete-loop
/// carrier (`circle`, `circle_split`) is a row like any other, and one
/// written into a chain is held until the lowering refuses it
/// ([`Self::program`]).
///
/// The kernel's [`Step`] at plain numbers is a VIEW of it
/// ([`Self::step`]), taken to draw a row's fields and to preview; a
/// step written in the view comes back through [`Self::written`],
/// which keeps every argument the view did not move as it was written.
/// A step that lowers against the pen — to a trace's crossing, or along
/// its heading — has no view outside an evaluation, and is held, shown
/// and committed as written.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldStep(LoopEntry<Formula>);

/// Why a held step has no view at plain numbers ([`HeldStep::step`]).
#[derive(Clone, Debug, PartialEq)]
pub enum HeldStepFault {
    /// The step lowers against the pen its prefix leaves
    /// ([`HeldStep::runs_from_the_pen`]), which only an evaluation
    /// replays.
    Pen,
    /// A driven argument reads no one value.
    Unread(StepArg),
    /// A reading of a driven argument is not a number a literal holds.
    Reading(DimensionError),
    /// The resolver refused the step.
    Resolve(WrittenLoopFault),
}

impl HeldStep {
    /// **Every step of `loop_`**, in authoring order.
    #[must_use]
    pub fn rows(loop_: &LoopEntry<Formula>) -> Vec<Self> {
        match loop_ {
            LoopEntry::Drawn(LoopProgram::Chain(steps)) => steps
                .iter()
                .map(|step| Self(LoopProgram::Chain(vec![step.clone()]).into()))
                .collect(),
            // A block is held whole until the editor writes one
            // (`work/vseam/the-profile-editor-shows-and-writes-a-repeated-loop-or-run.md`).
            whole @ (LoopEntry::Drawn(
                LoopProgram::Circle { .. }
                | LoopProgram::CircleSplit { .. }
                | LoopProgram::Ellipse { .. }
                | LoopProgram::Rectangle { .. },
            )
            | LoopEntry::Each { .. }) => vec![Self(whole.clone())],
        }
    }

    /// **The loop `rows` write**: a complete-loop row alone is
    /// its own form, and every other list is the chain of its steps.
    ///
    /// # Errors
    ///
    /// [`RecordedProgramError::CarrierInChain`] for a complete-loop row
    /// among other rows — the lift's refusal of the same list.
    pub fn program(rows: &[Self]) -> Result<LoopEntry<Formula>, RecordedProgramError> {
        if let [
            Self(
                whole @ (LoopEntry::Drawn(
                    LoopProgram::Circle { .. }
                    | LoopProgram::CircleSplit { .. }
                    | LoopProgram::Ellipse { .. }
                    | LoopProgram::Rectangle { .. },
                )
                | LoopEntry::Each { .. }),
            ),
        ] = rows
        {
            return Ok(whole.clone());
        }
        let mut chain = Vec::with_capacity(rows.len());
        for Self(row) in rows {
            match row {
                LoopEntry::Drawn(LoopProgram::Chain(steps)) => {
                    chain.extend(steps.iter().cloned());
                }
                LoopEntry::Drawn(
                    LoopProgram::Circle { .. }
                    | LoopProgram::CircleSplit { .. }
                    | LoopProgram::Ellipse { .. }
                    | LoopProgram::Rectangle { .. },
                )
                | LoopEntry::Each { .. } => {
                    return Err(RecordedProgramError::CarrierInChain);
                }
            }
        }
        Ok(LoopProgram::Chain(chain).into())
    }

    /// **`step` written fresh**: every argument a literal, in the unit
    /// `noted` names for its role, else in `notation` ([`path_program`]).
    ///
    /// # Errors
    ///
    /// [`path_program`]'s: a non-finite field.
    pub fn fresh(
        step: Step<f64>,
        notation: Notation,
        noted: &dyn Fn(StepArg) -> Option<UnitDef>,
    ) -> Result<Self, RecordedProgramError> {
        path_program(&[step], notation, &|_, arg| noted(arg)).map(|step| Self(step.into()))
    }

    /// The step as one loop's program, its arguments addressed by role
    /// (`SlotId::Profile` at loop 0, step 0).
    fn node(&self) -> Node<ProfileProgram<Formula>, Formula> {
        Node::Profile(ProfileProgram {
            loops: vec![self.0.clone()],
            ids: Vec::new(),
            on: None,
        })
    }

    fn of_node(node: Node<ProfileProgram<Formula>, Formula>) -> Self {
        let Node::Profile(ProfileProgram { mut loops, .. }) = node else {
            unreachable!("a held step is addressed as a profile node")
        };
        let (Some(program), true) = (loops.pop(), loops.is_empty()) else {
            unreachable!("a held step is addressed as a one-loop program")
        };
        Self(program)
    }

    /// **Each argument, by role, as it is written.**
    #[must_use]
    pub fn args(&self) -> Vec<(StepArg, Formula)> {
        let node = self.node();
        node.own_slots()
            .into_iter()
            .filter_map(|slot| match slot {
                SlotId::Profile { arg, .. } => Some((arg, node.expr(slot)?.clone())),
                _ => None,
            })
            .collect()
    }

    /// **The step with argument `arg` written as `formula`** — `None`
    /// where the step has no such role.
    #[must_use]
    pub fn with_arg(&self, arg: StepArg, formula: Formula) -> Option<Self> {
        let mut node = self.node();
        *node.expr_mut(SlotId::Profile {
            loop_: 0,
            step: 0,
            arg,
        })? = formula;
        Some(Self::of_node(node))
    }

    /// The step's verb and structural tags, values erased.
    fn shape(&self) -> StepShape {
        let [shape] = self.0.shape()[..] else {
            unreachable!("a held step is a one-step program")
        };
        shape
    }

    /// **The path verb this step is written with** — `None` for the
    /// heading along a trace, which the editor says in words of its own
    /// ([`Self::words`]) though it lowers to `toward`.
    #[must_use]
    pub fn verb(&self) -> Option<Verb> {
        match &self.0 {
            LoopEntry::Drawn(LoopProgram::Chain(steps))
                if matches!(steps.as_slice(), [ProgramStep::AlongTrace { .. }]) =>
            {
                None
            }
            LoopEntry::Drawn(
                LoopProgram::Chain(_)
                | LoopProgram::Circle { .. }
                | LoopProgram::CircleSplit { .. }
                | LoopProgram::Ellipse { .. }
                | LoopProgram::Rectangle { .. },
            )
            | LoopEntry::Each { .. } => Some(self.shape().verb()),
        }
    }

    /// **Whether `now` draws the pieces `self` drew**: the same verb,
    /// whose role list it draws from, and the same piece count.
    #[must_use]
    pub fn draws_as(&self, now: &Self) -> bool {
        let (was, now) = (self.shape(), now.shape());
        was.verb() == now.verb() && was.pieces() == now.pieces()
    }

    /// **Whether the step lowers against the pen its prefix leaves** —
    /// heads along a trace, or runs to its crossing
    /// ([`pncad::document::pen_run`]) — read off its shape: only an
    /// evaluation replays the prefix such a step reads.
    #[must_use]
    pub fn runs_from_the_pen(&self) -> bool {
        pncad::document::pen_run(self.shape()).is_some()
    }

    /// **This step over a document that re-wrote `was` as `now`** —
    /// the committed step it was loaded as, before and after a change
    /// that moved no value (a unit picked at a slot's door). Every
    /// argument still written as `was` wrote it ([`written_as`]) takes
    /// `now`'s formula; every other literal at a role whose unit `now`
    /// changed is written in the new unit, since that is the unit its
    /// field now shows.
    #[must_use]
    pub fn rebased(&self, was: &Self, now: &Self) -> Self {
        let (old, new) = (was.node(), now.node());
        let mut held = self.node();
        for slot in held.own_slots() {
            let (Some(old), Some(new)) = (old.expr(slot), new.expr(slot)) else {
                continue;
            };
            let SlotId::Profile { arg, .. } = slot else {
                continue;
            };
            let Some(formula) = held.expr_mut(slot) else {
                unreachable!("`Node::own_slots` is the domain of `Node::expr_mut`")
            };
            if written_as(formula, old) {
                *formula = new.clone();
                continue;
            }
            let (Some(quantity), Some(unit)) = (formula.as_quantity(), new.display_unit()) else {
                continue;
            };
            if old.display_unit() == Some(unit) {
                continue;
            }
            let renamed = Formula::literal_with_unit(quantity.value(), arg.dimension(), unit)
                .ok()
                .and_then(|f| f.with_distribution(quantity.distribution().cloned()).ok());
            if let Some(renamed) = renamed {
                *formula = renamed;
            }
        }
        Self::of_node(held)
    }

    /// **The step at plain numbers** — what its row's fields draw and
    /// the preview replays: each literal the value it is written as,
    /// each other argument `reading` of its role, resolved through the
    /// document layer's own resolver ([`resolve_written_loops`]).
    ///
    /// # Errors
    ///
    /// [`HeldStepFault`]: a step that lowers against the pen, a driven
    /// argument with no reading, a reading no literal holds, or a step
    /// the resolver refuses.
    pub fn step(
        &self,
        reading: &dyn Fn(StepArg) -> Option<f64>,
        tol: Tol,
    ) -> Result<Step<f64>, HeldStepFault> {
        if self.runs_from_the_pen() {
            return Err(HeldStepFault::Pen);
        }
        let mut node = self.node();
        for slot in node.own_slots() {
            let SlotId::Profile { arg, .. } = slot else {
                continue;
            };
            let Some(formula) = node.expr_mut(slot) else {
                unreachable!("`Node::own_slots` is the domain of `Node::expr_mut`")
            };
            if formula.literal_or_zero().is_none() {
                let value = reading(arg).ok_or(HeldStepFault::Unread(arg))?;
                *formula =
                    Formula::literal(value, arg.dimension()).map_err(HeldStepFault::Reading)?;
            }
        }
        let Self(read) = Self::of_node(node);
        let resolved = resolve_written_loops(&[read], tol).map_err(HeldStepFault::Resolve)?;
        let Some(step) = resolved.into_iter().flatten().next() else {
            unreachable!("a one-step program resolves to one step")
        };
        Ok(step)
    }

    /// **`step` written over this step** — what a row's fields and
    /// controls write back. An expression is always kept (only an entry
    /// typed into its field writes over one), and so is a literal `step`
    /// did not move; every other argument is a literal of `step`'s
    /// number, in the unit the literal it replaces is written in, else
    /// the one `noted` names for its role, else `notation`'s. A `step` of
    /// another verb is written over it at the parts both verbs have
    /// ([`shared_role`]).
    ///
    /// # Errors
    ///
    /// [`path_program`]'s: a non-finite field.
    pub fn written(
        &self,
        step: Step<f64>,
        notation: Notation,
        noted: &dyn Fn(StepArg) -> Option<UnitDef>,
    ) -> Result<Self, RecordedProgramError> {
        let was = self.node();
        let over = |arg| {
            was.expr(SlotId::Profile {
                loop_: 0,
                step: 0,
                arg: shared_role(self.shape(), shape_of_recorded(&step), arg)?,
            })
        };
        let shown = |arg| {
            over(arg)
                .and_then(Formula::display_unit)
                .or_else(|| noted(arg))
        };
        let mut now = Self::fresh(step, notation, &shown)?.node();
        for slot in now.own_slots() {
            let SlotId::Profile { arg, .. } = slot else {
                continue;
            };
            let Some(old) = over(arg) else {
                continue;
            };
            let Some(new) = now.expr_mut(slot) else {
                unreachable!("`Node::own_slots` is the domain of `Node::expr_mut`")
            };
            let kept = old.literal_or_zero().is_none_or(|value| {
                new.literal_or_zero().map(f64::to_bits) == Some(value.to_bits())
            });
            if kept {
                *new = old.clone();
            }
        }
        Ok(Self::of_node(now))
    }

    /// **`now` with every number that `self` has too and `keeps` holds** as
    /// `self` has it: each argument at the part both verbs have
    /// ([`shared_role`]).
    fn shared_with(&self, now: &Self, keeps: impl Fn(StepArg) -> bool) -> Self {
        let (was, mut now) = (self.node(), now.clone());
        let shapes = (self.shape(), now.shape());
        for (arg, _) in now.args() {
            if !keeps(arg) {
                continue;
            }
            let held = shared_role(shapes.0, shapes.1, arg).and_then(|arg| {
                was.expr(SlotId::Profile {
                    loop_: 0,
                    step: 0,
                    arg,
                })
            });
            if let Some(written) = held.and_then(|held| now.with_arg(arg, held.clone())) {
                now = written;
            }
        }
        now
    }

    /// **The step in words, as it is written** — what the editor shows
    /// for a step it has no view of: its verb, any trace it reads, and
    /// each argument said in the one shape ([`crate::props::Equation`]):
    /// `x = w / 2 = 0.05 m`, from its row in `rows` (the argument as the
    /// draft holds it, [`crate::props::slot_equation`]). An argument
    /// with no row is said from its formula alone, as `doc` writes a
    /// formula (`Doc::unparse`, which names the variables it reads), its
    /// value unread ([`crate::props::NO_VALUE`]) where an expression
    /// drives it.
    #[must_use]
    pub fn words(
        &self,
        doc: &Doc<ProfileProgram>,
        rows: &[(StepArg, crate::props::SlotRow)],
        notation: Notation,
    ) -> String {
        let verb = self.verb().map_or("", Verb::phrase);
        format!("{verb}{}", self.words_after_verb(doc, rows, notation))
    }

    /// **[`Self::words`] after its verb**: the whole of the words for a
    /// step with no verb ([`Self::verb`]: a run along the trace).
    #[must_use]
    pub fn words_after_verb(
        &self,
        doc: &Doc<ProfileProgram>,
        rows: &[(StepArg, crate::props::SlotRow)],
        notation: Notation,
    ) -> String {
        let mut said = match &self.0 {
            LoopEntry::Drawn(LoopProgram::Chain(steps)) => match steps.as_slice() {
                [ProgramStep::AlongTrace { sense }] => format!(
                    "along the trace, {}",
                    match sense {
                        TraceSense::With => "with it",
                        TraceSense::Against => "against it",
                    }
                ),
                [step] => {
                    let mut said = String::new();
                    for target in step_targets(step) {
                        if let Some(words) = trace_target_words(target) {
                            said.push_str(&format!(" {words}"));
                        }
                    }
                    said
                }
                _ => unreachable!("a held step is a one-step program"),
            },
            LoopEntry::Drawn(
                LoopProgram::Circle { .. }
                | LoopProgram::CircleSplit { .. }
                | LoopProgram::Ellipse { .. }
                | LoopProgram::Rectangle { .. },
            )
            | LoopEntry::Each { .. } => String::new(),
        };
        for (arg, formula) in self.args() {
            let label = arg.label();
            let argument = match rows.iter().find(|(each, _)| *each == arg) {
                Some((_, row)) => {
                    crate::props::slot_equation(row, Some(label), notation).to_string()
                }
                None => {
                    let written = crate::props::shown_formula(doc, &formula);
                    let literal = formula.literal_or_zero().is_some();
                    crate::props::Equation {
                        name: Some(label),
                        expression: (!literal).then_some(written.as_str()),
                        value: if literal {
                            written.clone()
                        } else {
                            crate::props::NO_VALUE.to_owned()
                        },
                    }
                    .to_string()
                }
            };
            said.push_str(&format!(", {argument}"));
        }
        said
    }
}

/// **Whether two steps at plain numbers are one step** — what tells
/// the edit door a row's fields moved: two one-step paths that author
/// the same loop ([`authors_same_loops`]).
#[must_use]
pub fn same_step(a: &Step<f64>, b: &Step<f64>) -> bool {
    authors_same_loops(&[vec![*a]], &[vec![*b]])
}

/// **Whether `held` is written as `was`**: the same formula at the
/// bits, in the same unit. The one test of an argument "unmoved, kept
/// as written" between a held program and the program it was loaded
/// from — the session's carry of a kept step's variables and the
/// draft's rebase over a re-written document both ask it.
#[must_use]
pub fn written_as(held: &Formula, was: &Formula) -> bool {
    held.bit_eq(was) && held.display_unit() == was.display_unit()
}

/// **Whether `a` is written as `b`, argument for argument**
/// ([`written_as`]) — `==` tells programs apart by value alone, blind
/// to the unit each argument is written in.
#[must_use]
pub fn programs_written_as(a: &ProfileProgram<Formula>, b: &ProfileProgram<Formula>) -> bool {
    if a != b {
        return false;
    }
    let (a, b) = (Node::Profile(a.clone()), Node::Profile(b.clone()));
    a.own_slots()
        .into_iter()
        .all(|slot| match (a.expr(slot), b.expr(slot)) {
            (Some(a), Some(b)) => written_as(a, b),
            (a, b) => a.is_none() && b.is_none(),
        })
}

/// The targets a step runs to, in field order.
fn step_targets(step: &ProgramStep<Formula>) -> Vec<&ProgramTarget<Formula>> {
    fn of_spec(spec: &ProgramArcData<Formula>) -> Option<&ProgramTarget<Formula>> {
        match spec {
            ProgramArcData::Bulge { target, .. }
            | ProgramArcData::Via { target, .. }
            | ProgramArcData::Center { target, .. }
            | ProgramArcData::End { target } => Some(target),
            ProgramArcData::Radius { .. }
            | ProgramArcData::Sweep { .. }
            | ProgramArcData::ArcLen { .. } => None,
        }
    }
    match step {
        ProgramStep::LineTo(target) | ProgramStep::EllipseTo { target, .. } => vec![target],
        ProgramStep::ArcTo(spec)
        | ProgramStep::FilletArc { spec, .. }
        | ProgramStep::ArcFillet { spec, .. } => of_spec(spec).into_iter().collect(),
        ProgramStep::ArcFilletArc { spec, spec2, .. } => {
            of_spec(spec).into_iter().chain(of_spec(spec2)).collect()
        }
        ProgramStep::FilletOne(fillet) => {
            let (from, to) = match fillet {
                ProgramRounding::Lines { .. } => (None, None),
                ProgramRounding::OntoArc { to, .. } => (None, Some(to)),
                ProgramRounding::OffArc { from, to, .. } => match to {
                    ProgramFilletTo::Line(_) => (Some(from), None),
                    ProgramFilletTo::Arc(to) => (Some(from), Some(to)),
                },
            };
            let arrival = to.and_then(|to| match to {
                ProgramArcArrival::Center { target, .. } => Some(target),
                ProgramArcArrival::Radius { .. } | ProgramArcArrival::Via { .. } => None,
            });
            from.and_then(of_spec).into_iter().chain(arrival).collect()
        }
        _ => Vec::new(),
    }
}

/// The words for a target the pen's run finds: a trace's crossing.
/// A written coordinate is an argument, said with the others.
fn trace_target_words(target: &ProgramTarget<Formula>) -> Option<String> {
    match target {
        ProgramTarget::OnTrace { face, crossing } => Some(format!(
            "until it {} traced face {face} (crossing {})",
            crossing.passage.word(),
            crossing.nth
        )),
        _ => None,
    }
}

/// **The loops of a committed profile as the editor holds them** —
/// each loop's steps as written ([`held_rows`] of [`held_written`]),
/// so every stored profile opens, a step that reads a trace or the pen
/// included.
///
/// # Errors
///
/// [`held_written`]'s.
pub fn held_loops(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Result<Vec<Vec<HeldStep>>, HeldRefusal> {
    held_written(doc, node).map(|written| held_rows(&written))
}

/// **A committed profile's program as the editor loads it** — as
/// written ([`written_program`]), once it is known to be a profile or
/// a path whose every argument is written.
///
/// # Errors
///
/// [`HeldRefusal`]: the node is no profile or path, or lists an argument it
/// carries no expression for.
pub fn held_written(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Result<ProfileProgram<Formula>, HeldRefusal> {
    let Some((read, program)) = steps_of(doc, node) else {
        return Err(HeldRefusal::NoSteps {
            node: crate::nodes::Named::of(doc, node),
        });
    };
    held_program((crate::nodes::Named::of(doc, node), read), program)
        .map(|()| written_program(doc, program))
}

/// **Whether the editor can hold `program`**, a program in hand —
/// `node` only names it in a refusal, spoken by the caller from the
/// document that holds it.
///
/// # Errors
///
/// [`HeldRefusal::Unwritten`] for an argument the node lists and
/// carries no expression for.
pub fn held_program(
    (node, read): (crate::nodes::Named, ReadAs),
    program: &ProfileProgram,
) -> Result<(), HeldRefusal> {
    // An address the slot walk lists and `expr` denies is the node
    // layer's broken postcondition, which `props::slot_row` reports as
    // a row; here it refuses.
    let held = Node::Profile(program.clone());
    let unwritten: Vec<SlotId> = held
        .own_slots()
        .into_iter()
        .filter(|slot| held.expr(*slot).is_none())
        .collect();
    if unwritten.is_empty() {
        Ok(())
    } else {
        Err(HeldRefusal::Unwritten {
            node,
            read,
            slots: unwritten,
        })
    }
}

/// **A program as written, held step by step** ([`HeldStep::rows`] of
/// each loop).
#[must_use]
pub fn held_rows(written: &ProfileProgram<Formula>) -> Vec<Vec<HeldStep>> {
    written.loops.iter().map(HeldStep::rows).collect()
}

/// **`program` as it was written** ([`Node::written`]): each argument
/// the formula its variable was written as — an anonymous variable's
/// value, a named one's reader. It is what the path editor loads from
/// and compares against: a value moved since the load (a `SetVarValue`
/// on an argument's anonymous variable) moves it, where the stored
/// program, which reads that variable by id, stays put.
#[must_use]
pub fn written_program(
    doc: &Doc<ProfileProgram>,
    program: &ProfileProgram,
) -> ProfileProgram<Formula> {
    let Node::Profile(written) = Node::Profile(program.clone()).written(doc) else {
        unreachable!("a profile node is written as a profile node")
    };
    written
}

/// **The edit that declares a cusp at a profile loop's junction, or a
/// path's** ([`pncad::document::FailureLever::DeclareCusp`]): the committed
/// program with `.cusp()` written before step `step` of loop `loop_`, or
/// in its place where that step is the turn that reverses the path,
/// every other step kept in place. `None` where `profile` is written in no
/// steps, the loop is no chain, or `step` opens no interior junction.
pub fn declare_cusp(
    doc: &Doc<ProfileProgram>,
    profile: RecipeNodeId,
    loop_: u32,
    step: usize,
) -> Option<crate::session::SessionOp> {
    let base = written_steps_of(doc, profile)?;
    let LoopEntry::Drawn(LoopProgram::Chain(steps)) = base.loops.get(loop_ as usize)? else {
        return None;
    };
    if step == 0 || step >= steps.len() {
        return None;
    }
    let turns = matches!(steps[step], ProgramStep::Turn(_));
    let at = step..step + usize::from(turns);
    steps_spliced(
        (profile, base),
        loop_ as usize,
        vec![(at, vec![ProgramStep::Cusp])],
    )
}

/// **The two steps of a path's bend after `steps`**, which end at the end
/// of a leg: on along that leg's heading, and an arc of [`PATH_BEND`]
/// through a quarter turn to the left, placed as a picked arc is
/// ([`placed_step`]).
#[must_use]
pub fn bend(
    steps: &[Step<f64>],
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> [Step<f64>; 2] {
    smoothly(Verb::ArcTo, steps, within, notation, tol)
}

/// **The two steps that take a path straight on after `steps`**, which
/// end at the end of a leg: on along that leg's heading, and a leg by a
/// length, as long as the last straight one.
#[must_use]
pub fn straight_on(
    steps: &[Step<f64>],
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> [Step<f64>; 2] {
    smoothly(Verb::Line, steps, within, notation, tol)
}

/// The step that goes on smoothly from the leg `steps` end at, and one of
/// `verb` placed after it.
fn smoothly(
    verb: Verb,
    steps: &[Step<f64>],
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> [Step<f64>; 2] {
    let smooth = [steps, &[Step::Tangent]].concat();
    let after = (verb, Some(TipState::DirectedIncoming), ReadAs::Path);
    let around: (&[_], &[_]) = (&smooth, &[]);
    [
        Step::Tangent,
        placed_step(after, None, around, within, notation, tol),
    ]
}

/// **The arcs of a swept path that leave a leg at a corner**, from the
/// refused corner on, each as it is drawn: what a bend is made of.
pub(crate) struct CornerArcs {
    path: RecipeNodeId,
    base: ProfileProgram<Formula>,
    held: Vec<HeldStep>,
    notation: Notation,
    /// In the order of the path; there is at least one.
    pub(crate) arcs: Vec<CornerArc>,
}

/// **One arc of [`CornerArcs`]**.
pub(crate) struct CornerArc {
    /// The drawn leg it is.
    pub(crate) leg: usize,
    /// The step it is written by.
    step: usize,
    radius: f64,
    side: ArcSide,
    turn: f64,
}

impl CornerArc {
    /// Whether its bend can be given [`PATH_BEND`] for a wider one.
    pub(crate) fn widens(&self) -> bool {
        self.radius < PATH_BEND
    }
}

impl CornerArcs {
    /// [`PATH_BEND`] as the path's author writes a length.
    pub(crate) fn wide(&self) -> String {
        crate::props::written_text(PATH_BEND, self.notation.length.def())
    }

    /// **The edit that bends the first of them, one for each of `wide`**:
    /// each goes on smoothly from the leg before it, with the side and the
    /// turn it is drawn with, and its radius, or [`PATH_BEND`] where `wide`
    /// says so.
    pub(crate) fn bent(&self, wide: &[bool]) -> Option<crate::session::SessionOp> {
        let unit = |arg| authored_unit(&self.held, arg, self.notation);
        let written = (self.arcs.iter().zip(wide))
            .map(|(arc, &wide)| {
                let bend = Step::ArcTo(ArcData::Sweep {
                    r: if wide { PATH_BEND } else { arc.radius },
                    side: arc.side,
                    angle: arc.turn,
                });
                let bent = [Step::Tangent, bend]
                    .map(|step| HeldStep::fresh(step, self.notation, &unit))
                    .into_iter()
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?;
                match HeldStep::program(&bent).ok()? {
                    LoopEntry::Drawn(LoopProgram::Chain(bent)) => {
                        Some((arc.step..arc.step + 1, bent))
                    }
                    _ => None,
                }
            })
            .collect::<Option<Vec<_>>>()?;
        steps_spliced((self.path, self.base.clone()), 0, written)
    }
}

/// **The arcs that a press on `sweep`'s refusal bends** ([`CornerArcs`]):
/// those of its committed path that leave a leg at a corner, from the
/// corner after drawn leg `after` on. An arc counts where it is written
/// straight after a leg and no expression drives it, which the edit would
/// write a number over. `None` where the arc at `after` does not, or a step
/// has no plain numbers.
///
/// The radius and the turn are read off what an arc draws, to six figures
/// of the units that the path is written in, else `notation`'s: no form
/// that an arc straight after a leg takes is written by either.
pub(crate) fn corner_arcs(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    (sweep, after): (RecipeNodeId, usize),
    notation: Notation,
    tol: Tol,
) -> Option<CornerArcs> {
    let Node::Sweep {
        motion: SweepMotion::Path { path, .. },
        ..
    } = doc.node(sweep)?
    else {
        return None;
    };
    let (path, _) = doc.defined_by(*path)?;
    let ValuePayload::Path(value) = &evaluation.value(path)?.payload else {
        return None;
    };
    let chain = &value.chain;
    let base = written_steps_of(doc, path)?;
    let held = held_rows(&base).pop()?;
    let rows = crate::props::slot_rows(doc, path);
    let steps = (held.iter().enumerate())
        .map(|(step, held)| {
            let reading = |arg| {
                let slot = SlotId::Profile {
                    loop_: 0,
                    step: u32::try_from(step).ok()?,
                    arg,
                };
                let value = rows.iter().find(|row| row.slot == slot)?.value.as_ref();
                value.ok()?.one().map(|value| value.as_f64())
            };
            held.step(&reading, tol)
        })
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    let own = (profile_plane(), ReadAs::Path);
    let (picture, _) = self::drawn(own, std::slice::from_ref(&steps), tol, LEG_MAP_CHORD);
    let picture = picture.ok()?;
    let owners = picture.loops.first()?.legs()?;
    let unit = |arg| authored_unit(&held, arg, notation);
    let written_in = Notation {
        length: (unit(StepArg::TargetX).and_then(UnitDef::as_length)).unwrap_or(notation.length),
        angle: (unit(StepArg::AngleVal).and_then(UnitDef::as_angle)).unwrap_or(notation.angle),
    };
    let driven = |(_, formula): &(_, Formula)| formula.literal_or_zero().is_none();
    let arcs: Vec<CornerArc> = (chain.joints().enumerate())
        .zip(chain.legs().skip(1))
        .skip(after)
        .filter_map(|((before, joint), leg)| {
            let pncad::profile::JointKind::Corner { .. } = joint.kind else {
                return None;
            };
            let pncad::profile::ConstructedSegment::Arc { arc, .. } = leg.segment else {
                return None;
            };
            let step = *owners.get(before + 1)?;
            let bends = steps[step].verb() == Verb::ArcTo
                && tip_state_at(&steps, step, tol) == Some(TipState::DirectedPoint)
                && !held[step].args().iter().any(driven);
            bends.then(|| CornerArc {
                leg: before + 1,
                step,
                radius: six_figures(arc.radius, written_in.length.def()),
                side: if arc.sweep < 0.0 {
                    ArcSide::Right
                } else {
                    ArcSide::Left
                },
                turn: six_figures(arc.sweep.abs(), written_in.angle.def()),
            })
        })
        .collect();
    (arcs.first()?.leg == after + 1).then_some(CornerArcs {
        path,
        base,
        held,
        notation: written_in,
        arcs,
    })
}

/// **Whether `sweep` is refused, as drawn, at the corner after drawn leg
/// `after` of its path**, whatever refuses it first. The section pivots
/// there about an axis through the path, so it is refused where the section
/// reaches to that axis or past it, on the side that the corner turns to.
/// `false` where that leg meets the next at no corner, or a value is
/// missing.
pub(crate) fn refused_at_corner(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    (sweep, after): (RecipeNodeId, usize),
) -> bool {
    let reaches = || {
        let Node::Sweep {
            section: profile,
            motion: SweepMotion::Path { path, .. },
        } = doc.node(sweep)?
        else {
            return None;
        };
        let ValuePayload::Path(path) = &evaluation.value(doc.defined_by(*path)?.0)?.payload else {
            return None;
        };
        let kind = path.chain.joints().nth(after)?.kind;
        let pncad::profile::JointKind::Corner { .. } = kind else {
            return None;
        };
        let (sine, _) = kind.turn()?;
        let rows = crate::props::slot_rows(doc, sweep);
        let heading = rows.iter().find(|row| row.slot == SlotId::Heading)?;
        let heading = heading.value.as_ref().ok()?.one()?.as_f64();
        // The path's left runs along the heading.
        let inside = [
            pncad::geom_core::Real::cos(heading),
            pncad::geom_core::Real::sin(heading),
        ]
        .map(|along| along * sine.signum());
        let profile = doc.defined_by(*profile)?.0;
        let section = drawing(doc, evaluation, LEG_MAP_CHORD, profile)?.ok()?;
        let mut points = section.loops.iter().flat_map(|drawn| &drawn.points);
        Some(points.any(|at| at[0] * inside[0] + at[1] * inside[1] >= -LEG_MAP_CHORD))
    };
    reaches().unwrap_or(false)
}

/// **`value` to six figures of `unit`**: a round number of it stays short.
fn six_figures(value: f64, unit: UnitDef) -> f64 {
    let shown = unit.quotient(value);
    #[allow(clippy::cast_possible_truncation)]
    let first = libm::log10(shown.abs()).floor() as i32;
    crate::props::from_written(crate::props::round_at(shown, first - 5), unit)
}

/// **The edit that puts each of `written` in the place of its steps** of
/// loop `loop_` of `node`, whose program as written is `base`: every other
/// step is kept in place. The places are in order and apart. `None` where
/// the loop is no chain.
fn steps_spliced(
    (node, base): (RecipeNodeId, ProfileProgram<Formula>),
    loop_: usize,
    written: Vec<(core::ops::Range<usize>, Vec<ProgramStep<Formula>>)>,
) -> Option<crate::session::SessionOp> {
    let mut loops = base.loops.clone();
    let mut ids = base.kept_in_place();
    let LoopEntry::Drawn(LoopProgram::Chain(steps)) = loops.get_mut(loop_)? else {
        return None;
    };
    let ids_of = ids.get_mut(loop_)?;
    // From the last, so that a place before one is still where it was.
    for (at, written) in written.into_iter().rev() {
        ids_of.splice(at.clone(), written.iter().map(|_| None));
        steps.splice(at, written);
    }
    Some(crate::session::SessionOp::EditSteps {
        node,
        base,
        loops,
        ids,
    })
}

/// **The unit the author of `steps` writes `arg`'s quantity in**: the
/// unit most of their arguments of that quantity read in
/// ([`crate::props::rendering_unit`]), the working `notation`'s on a tie
/// or where none has the quantity. A literal zero does not count, since
/// it reads the same in every unit.
pub(crate) fn authored_unit<'a>(
    steps: impl IntoIterator<Item = &'a HeldStep>,
    arg: StepArg,
    notation: Notation,
) -> Option<UnitDef> {
    let dimension = arg.dimension();
    let working = crate::props::rendering_unit(dimension, None, notation)?;
    let mut counts: Vec<(UnitDef, usize)> = Vec::new();
    for (each, formula) in steps.into_iter().flat_map(HeldStep::args) {
        if each.dimension() != dimension || formula.literal_or_zero() == Some(0.0) {
            continue;
        }
        let Some(unit) = crate::props::rendering_unit(dimension, formula.display_unit(), notation)
        else {
            continue;
        };
        match counts.iter_mut().find(|(seen, _)| *seen == unit) {
            Some((_, count)) => *count += 1,
            None => counts.push((unit, 1)),
        }
    }
    let most = counts.iter().map(|(_, count)| *count).max().unwrap_or(0);
    let leading: Vec<UnitDef> = counts
        .into_iter()
        .filter(|(_, count)| *count == most)
        .map(|(unit, _)| unit)
        .collect();
    Some(match leading.as_slice() {
        [one] => *one,
        _ => working,
    })
}

/// **Whether `loops` under `ids` is `base` itself** — every step kept
/// in place and the program bit-equal to `base`, blind to notation: a
/// `DocEdit::SetProgram` of them would write nothing. `base` is the
/// program as written ([`written_program`]) for loops the editor holds,
/// or as re-authored ([`Node::authored`]) for loops whose unmoved
/// arguments carry their variables.
#[must_use]
pub fn is_committed(
    base: &ProfileProgram<Formula>,
    loops: &[LoopEntry<Formula>],
    ids: &[Vec<Option<StepId>>],
) -> bool {
    ids == base.kept_in_place().as_slice()
        && base.loops.len() == loops.len()
        && *base
            == ProfileProgram {
                loops: loops.to_vec(),
                ids: base.ids.clone(),
                on: base.on.clone(),
            }
}

/// **The gesture that continues a chain tangent to a face's trace**
/// (D10, "Constructing a coincidence"): after a row of the chain
/// ([`traced_loop`]), the piece runs on along its heading to the
/// `crossing` of the traced face, and the chain heads on along the
/// trace there, `sense` it. It writes the document's own two steps, so
/// the heading is the evaluation's reading of the trace at every
/// evaluation, never a number this crate read off a drawing.
///
/// The branches are the document's: which crossing (its passage and
/// count along the piece) and which sense. A branch the piece does not
/// make refuses typed at evaluation, naming it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceGesture {
    /// Which crossing of the traced face the piece runs to.
    pub crossing: TraceCrossing,
    /// The heading along the trace there.
    pub sense: TraceSense,
}

impl Default for TraceGesture {
    /// Out of the face's material at the first crossing, and on with
    /// the trace.
    fn default() -> Self {
        Self {
            crossing: TraceCrossing::first(TracePassage::Leave),
            sense: TraceSense::With,
        }
    }
}

/// Why a chain with a [`TraceGesture`] does not lower
/// ([`traced_loop`]).
#[derive(Debug)]
pub enum TracedLoopError {
    /// A row's literal, or the chain's shape, refused at the lift.
    Program(RecordedProgramError),
    /// The rows are a complete-loop verb, not a chain a piece runs on
    /// from.
    NotAChain,
    /// The gesture follows a row the chain does not have.
    NoSuchRow {
        /// The row named.
        after: usize,
        /// How many rows the chain has.
        rows: usize,
    },
}

impl core::fmt::Display for TracedLoopError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Program(e) => write!(f, "{e}"),
            Self::NotAChain => f.write_str("only a chain continues along a trace"),
            Self::NoSuchRow { after, rows } => write!(
                f,
                "the trace follows row {}, and the chain has {rows}",
                after + 1
            ),
        }
    }
}

impl core::error::Error for TracedLoopError {}

/// **A chain of `steps` with `gesture` written after row `after`**,
/// reading the traced face `face`: the chain lowered as
/// [`path_program`] lowers a path, row for step, and the gesture's two
/// steps ([`pncad::trace::Chain::onto_trace`]) after row `after`.
///
/// # Errors
///
/// [`TracedLoopError`].
pub fn traced_loop(
    steps: &[Step<f64>],
    after: usize,
    gesture: &TraceGesture,
    face: u32,
    notation: Notation,
) -> Result<pncad::trace::Chain, TracedLoopError> {
    let lowered = path_program(steps, notation, &|_, _| None).map_err(TracedLoopError::Program)?;
    let LoopProgram::Chain(mut head) = lowered else {
        return Err(TracedLoopError::NotAChain);
    };
    if after >= head.len() {
        return Err(TracedLoopError::NoSuchRow {
            after,
            rows: head.len(),
        });
    }
    let tail = head.split_off(after + 1);
    Ok(pncad::trace::Chain::of_steps(head)
        .onto_trace(face, gesture.crossing, gesture.sense)
        .then_steps(tail))
}

/// Why a committed node cannot be held by the path editor.
#[derive(Clone, Debug, PartialEq)]
pub enum HeldRefusal {
    /// The node is neither a profile nor a path.
    NoSteps {
        /// The node named, as the document held it.
        node: crate::nodes::Named,
    },
    /// The node lists arguments it carries no expression for, so
    /// there is no number to hold for them.
    Unwritten {
        /// The node, as the document held it.
        node: crate::nodes::Named,
        /// What its steps are read as.
        read: ReadAs,
        /// Every such argument, in slot order.
        slots: Vec<SlotId>,
    },
}

impl core::fmt::Display for HeldRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoSteps { node } => write!(f, "{node} is not a profile or a path"),
            Self::Unwritten { node, read, slots } => {
                let labels: Vec<String> = slots.iter().map(|slot| slot.label(*read)).collect();
                write!(
                    f,
                    "{node} lists {} and carries no expression for it",
                    labels.join(", ")
                )
            }
        }
    }
}

impl core::error::Error for HeldRefusal {}

// ------------------------------------------------------------------
// The preview: what the loops being authored would actually draw
// ------------------------------------------------------------------

/// **The plane a profile is authored on**: the profile's own `xy`, the
/// kernel's own mint ([`SketchPlane::xy`]). A free profile stands in no
/// space, so where it is drawn is the picture's alone: here, under a
/// display frame of its own, the identity until it is free-moved
/// ([`crate::display::FrameKey::Outline`]).
pub fn profile_plane() -> SketchPlane<f64> {
    SketchPlane::xy()
}

/// A trace tick's half-length, as a share of the span the points cover:
/// long enough to read the tangent's direction, short enough that ticks
/// of neighbouring points do not overlap at the default ray count.
const TRACE_TICK: f64 = 0.02;

/// A trace tick's half-length where the points cover no span (one point
/// on the origin), metres: a millimetre.
const TRACE_TICK_FLOOR: f64 = 1.0e-3;

/// **A face's trace, drawn on `plane`** — the plane the form's profile
/// is drawn on, in whose coordinates [`pncad::trace::sketch_trace`]
/// read each point ([`crate::session::SketchTrace::plane`]): each point
/// as a short leg along the trace's tangent there, headed with the
/// trace. Display only: no verdict, and nothing reads the points back.
#[must_use]
pub fn trace_preview(marks: &pncad::trace::TraceMarks, plane: SketchPlane<f64>) -> ProfilePreview {
    let span = marks
        .marks
        .iter()
        .map(|m| m.at.x.abs().max(m.at.y.abs()))
        .fold(0.0, f64::max);
    let tick = if span > 0.0 {
        span * TRACE_TICK
    } else {
        TRACE_TICK_FLOOR
    };
    let loops = marks
        .marks
        .iter()
        .map(|m| {
            PreviewLoop::unmapped(
                vec![
                    [m.at.x - m.tangent.x * tick, m.at.y - m.tangent.y * tick],
                    [m.at.x + m.tangent.x * tick, m.at.y + m.tangent.y * tick],
                ],
                vec![0],
                LoopEnd::Unfinished(None),
            )
        })
        .collect();
    ProfilePreview {
        plane,
        loops,
        invalid: None,
    }
}

/// **One drawn loop of a preview**: its polyline, and how the chain
/// it came from ends.
///
/// The pair is one value because the two facts are one drawing
/// decision. A closed loop's last point joins its first, which is what
/// [`ProfileLoop`](pncad::profile::ProfileLoop) means by being closed
/// by construction; an OPEN one's must not, and a consumer handed a bare
/// point list has nothing to read that from — it would either invent a
/// leg nobody authored or drop one that was.
#[derive(Clone, Debug)]
pub struct PreviewLoop {
    /// The flattened polyline, in sketch-plane metres.
    ///
    /// Only authored legs contribute points: a loop that does not close
    /// ([`LoopEnd::closes`]) ends at its last leg's end, and a drawing
    /// of it does not wrap.
    pub points: Vec<[f64; 2]>,
    /// Where in [`PreviewLoop::points`] the loop's OWN vertices sit —
    /// the leg ends, as against the subdivisions a flattened arc adds
    /// between them.
    ///
    /// Ascending, and `vertices[0]` is always `0`. It is carried
    /// because a consumer cannot recover it: an arc's interior points
    /// look exactly like its ends once they are a list of numbers.
    /// What it buys is the directed point at each step — a mark AT the
    /// tip, pointing the way the chain leaves it.
    pub vertices: Vec<usize>,
    /// How the authored chain ends.
    pub end: LoopEnd,
    /// **Which authored step drew each leg** — leg `k` runs from vertex
    /// `k` to the next — read off the record of the replay of the very
    /// steps this loop draws, so the map is this drawing's and no
    /// other's. `None` where no replay of them maps every leg drawn,
    /// and for a drawing that is no authored chain (a trace's marks, a
    /// committed profile in its canonical order). Private: only the
    /// preview's own replay sets it ([`PreviewLoop::legs`] reads it).
    legs: Option<Vec<usize>>,
}

impl PreviewLoop {
    /// **Where a loop cut short stops**, as an index into
    /// [`Self::points`]: the last vertex drawn, or the start where the
    /// drawn steps close; `None` for a loop with no vertex. The one
    /// answer the edit preview's refused tip and a failed profile's
    /// lit place read.
    #[must_use]
    pub fn cut_tip(&self, closes: bool) -> Option<usize> {
        if closes {
            self.vertices.first().copied()
        } else {
            self.vertices.last().copied()
        }
    }

    /// **A drawn loop no step drew**: a trace's marks, a datum's
    /// square, a committed profile in its canonical order — its legs
    /// map to no authored step.
    #[must_use]
    pub fn unmapped(points: Vec<[f64; 2]>, vertices: Vec<usize>, end: LoopEnd) -> Self {
        Self {
            points,
            vertices,
            end,
            legs: None,
        }
    }

    /// **Which authored step drew each leg** — leg `k` runs from vertex
    /// `k` to the next — off the record of the replay of the very steps
    /// this loop draws; `None` where it has no such record.
    #[must_use]
    pub fn legs(&self) -> Option<&[usize]> {
        self.legs.as_deref()
    }

    /// **The loop as drawn on `plane`**: its points in world
    /// coordinates, the first repeated last where the loop closes
    /// ([`LoopEnd::closes`]) and has a leg to close — a loop of one
    /// vertex is its point alone. The one home for where a loop is
    /// drawn: the viewport's legs are this polyline's consecutive pairs
    /// (its point, where it has one), and the pick index measures a
    /// cursor against the same list.
    pub fn drawn_on(&self, plane: &SketchPlane<f64>) -> Vec<Point3<f64>> {
        let mut points: Vec<Point3<f64>> = self
            .points
            .iter()
            .map(|&[x, y]| plane.to_world(Point2::new(x, y)))
            .collect();
        if self.end.closes()
            && points.len() > 1
            && let Some(&first) = points.first()
        {
            points.push(first);
        }
        points
    }
}

/// What the preview of a profile with no loops says: it draws nothing.
pub(crate) const NO_LOOPS: &str = "no loops yet, so nothing is drawn";

/// **How a drawn loop, or a drawn path, ends.** Only a chain produces
/// an end other than [`Self::Closed`]: every template shape closes by
/// construction.
#[derive(Clone, Debug)]
pub enum LoopEnd {
    /// The authored chain closes on its own.
    Closed,
    /// **A whole path** ([`ReadAs::Path`]): the chain ends open at a leg
    /// end, as a path does.
    Open,
    /// **Not finished**: the chain replayed to its last step and has
    /// no closing verb yet. What is missing is a step nobody has
    /// written.
    ///
    /// The cut says where it stops and how it goes on; `None` for a
    /// drawing no preview of steps made. What is drawn is what its steps
    /// draw ([`Short`]).
    Unfinished(Option<Cut>),
    /// **Refused**: replay refused a step the author wrote. The cut names
    /// it, or an earlier one whose geometry already stopped the drawing
    /// ([`preview`]). What is drawn is the longest prefix before that step
    /// whose drawing is fixed by authored steps alone, so the drawn tip
    /// is where the chain stops being drawable and a step after it is
    /// what has to change.
    ///
    /// Distinct from [`Self::Unfinished`] because the two ask different
    /// things of the author: an unfinished chain wants another step, a
    /// refused one wants a step it already has to be different.
    Refused(Cut),
}

/// **What stops a chain that does not close, or a refused one**: the
/// refusal, and how the drawn prefix ends.
#[derive(Clone, Debug)]
pub struct Cut {
    /// The refusal that stops the chain.
    pub refusal: PreviewError,
    /// Whether the drawn prefix closes by the author's own steps — a
    /// chain that closed and then went on, or whose last drawn leg
    /// lands on its start. Its tip is then the start.
    pub closes: bool,
}

impl LoopEnd {
    /// **Whether the last point joins the first.** Otherwise no leg back
    /// to the start is written, and a consumer must not draw one.
    #[must_use]
    pub fn closes(&self) -> bool {
        match self {
            Self::Closed => true,
            Self::Open => false,
            Self::Unfinished(cut) => cut.as_ref().is_some_and(|cut| cut.closes),
            Self::Refused(cut) => cut.closes,
        }
    }

    /// The refusal of a written step the loop was drawn short by, when
    /// it was.
    #[must_use]
    pub fn refusal(&self) -> Option<&PreviewError> {
        match self {
            Self::Refused(cut) => Some(&cut.refusal),
            Self::Closed | Self::Open | Self::Unfinished(_) => None,
        }
    }

    /// The refusal an unfinished chain was drawn short by, when it was.
    #[must_use]
    pub fn unfinished_refusal(&self) -> Option<&PreviewError> {
        match self {
            Self::Unfinished(cut) => cut.as_ref().map(|cut| &cut.refusal),
            Self::Closed | Self::Open | Self::Refused(_) => None,
        }
    }

    /// Whether the chain has not come to its end yet: a loop with no
    /// closing verb, or a path that stops short of a leg's end.
    #[must_use]
    pub fn is_unfinished(&self) -> bool {
        match self {
            Self::Unfinished(_) => true,
            Self::Closed | Self::Open | Self::Refused(_) => false,
        }
    }

    /// Whether what is drawn is the whole of what its steps are read as:
    /// a loop that closes, which is what validation has a verdict on, or a
    /// path.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        match self {
            Self::Closed | Self::Open => true,
            Self::Unfinished(_) | Self::Refused(_) => false,
        }
    }
}

/// **A candidate profile, replayed and flattened** — the picture a
/// form shows of the loops in front of it, before any of it is a
/// document.
///
/// Sketch-plane coordinates in metres, one polyline per loop. Nothing
/// here knows where the sketch plane is; the caller places the points
/// ([`SketchPlane::to_world`]) because the caller is the one drawing
/// them.
// `Default` and `PartialEq` left the derive with the plane's arrival:
// a `SketchPlane` has neither, an empty preview on an invented plane
// would be a picture of nowhere, and two previews are compared by what
// a test asks of them (their loops) rather than wholesale.
#[derive(Clone, Debug)]
pub struct ProfilePreview {
    /// **The plane the polylines below were placed on**, carried so
    /// the viewport draws them where the replay put them.
    ///
    /// Beside the drawing rather than looked up again by the drawer,
    /// for the reason the retired `form_plane` constant existed: the
    /// preview's placement and the picture's have to be one fact, and
    /// two lookups of a frame that can move between them are two
    /// places for that to stop being true.
    pub plane: SketchPlane<f64>,
    /// One polyline per loop, in authoring order.
    pub loops: Vec<PreviewLoop>,
    /// What validation said about the replayed loops — `None` when it
    /// passed.
    ///
    /// **Carried beside a drawn picture rather than in place of
    /// one.** A profile that replays but does not validate (loops
    /// that cross, a hole that is not inside its outer) has geometry,
    /// and refusing to draw it would hide exactly the shape somebody
    /// needs to look at to see what is wrong with it. The edit door
    /// takes it all the same (DESIGN `[recipe.doors]`: values can make
    /// it valid), and once it lands the document's evaluation is what
    /// says it failed.
    ///
    /// Always `None` while any loop is unfinished or refused
    /// ([`LoopEnd::is_whole`]): validation is a verdict on a profile,
    /// and a chain the author has not finished, or that refused, is
    /// not one yet.
    pub invalid: Option<ProfileError>,
}

impl ProfilePreview {
    /// Whether any drawn chain is unfinished — the state a commit must
    /// wait on, asked once here rather than spelled at each caller.
    pub fn has_unfinished_chain(&self) -> bool {
        self.loops.iter().any(|drawn| drawn.end.is_unfinished())
    }

    /// **What is wrong with this drawn preview**, when something is —
    /// the one partition of the value that both the sentence a surface
    /// draws ([`PreviewHold`]'s `Display`) and its salience
    /// ([`PreviewHold::tone`]) are read from. The edit door judges
    /// only what no values make valid (DESIGN `[recipe.doors]`), so an
    /// unfinished chain waits, and a change it takes lands whatever
    /// this says and shows its failure in the document.
    ///
    /// A refused loop is asked FIRST, the first one in authoring
    /// order: a step somebody wrote does not work, which outranks a
    /// chain that is merely unfinished. What validation refused is asked
    /// next, since [`preview`] keeps beside an unfinished chain only what
    /// stands whatever the chain becomes, and the first unfinished chain
    /// last.
    ///
    /// `None` is a drawn, valid preview: it holds nothing and has no
    /// verdict to say. What a surface shows under it — the loop count
    /// — is state, not a verdict, and has no tone.
    #[must_use]
    pub fn hold(&self) -> Option<PreviewHold<'_>> {
        if let Some(refused) = self.loops.iter().find_map(|drawn| drawn.end.refusal()) {
            Some(PreviewHold::Refusal(refused))
        } else if let Some(invalid) = &self.invalid {
            Some(PreviewHold::Invalid(invalid))
        } else {
            (self.loops.iter())
                .find_map(|drawn| drawn.end.unfinished_refusal())
                .map(PreviewHold::Unfinished)
        }
    }
}

/// **What is wrong with a drawn preview** — [`ProfilePreview::hold`]'s
/// answer, carrying its own sentence (`Display`) and its own tone.
#[derive(Clone, Copy, Debug)]
pub enum PreviewHold<'a> {
    /// What is drawn of a loop is the prefix before a written step's
    /// refusal ([`LoopEnd::Refused`]), and the sentence is the first
    /// refusal of its steps.
    Refusal(&'a PreviewError),
    /// A chain has not closed yet ([`LoopEnd::unfinished_refusal`]).
    /// What its steps draw is in the viewport, so the shape can be
    /// looked at while it is written. The sentence says where it stops
    /// and how a loop closes from there.
    Unfinished(&'a PreviewError),
    /// The loops that closed, refused by validation.
    Invalid(&'a ProfileError),
}

impl PreviewHold<'_> {
    /// **How loud a surface draws this hold** — the salience read off
    /// the value.
    ///
    /// [`Self::Unfinished`] is [`Tone::Advisory`]: the
    /// chain is unfinished, not wrong ([`PreviewError::is_unfinished`]
    /// states why), the voice [`PreviewError::tone`] gives an
    /// unfinished chain that could not be drawn. [`Self::Refusal`] is
    /// the refusal's own tone. [`Self::Invalid`] is
    /// [`Tone::Actionable`]: the loops cross, or a hole is not inside
    /// its outer, and the profile fails until the reader moves a step
    /// they wrote.
    #[must_use]
    pub fn tone(&self) -> Tone {
        match self {
            Self::Unfinished(_) => Tone::Advisory,
            Self::Refusal(refused) => refused.tone(),
            Self::Invalid(_) => Tone::Actionable,
        }
    }
}

impl core::fmt::Display for PreviewHold<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl PreviewHold<'_> {
    /// The loop this says is not closed, where that is what it says.
    #[must_use]
    pub fn not_closed(&self) -> Option<usize> {
        match self {
            Self::Refusal(refused) | Self::Unfinished(refused) => refused.not_closed(),
            Self::Invalid(_) => None,
        }
    }
}

impl Tell for PreviewHold<'_> {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Refusal(refused) | Self::Unfinished(refused) => refused.tell(notation, f),
            Self::Invalid(invalid) => write!(f, "does not validate: {invalid}"),
        }
    }
}

/// **A step order loop `loop_` does not have**, in the words evaluation
/// says it in ([`Order`]): a loop that does not close, or a path that
/// does not end, whether the preview drew the chain or could not, and a
/// step that cannot follow.
fn step_order(f: &mut core::fmt::Formatter<'_>, loop_: usize, order: Order) -> core::fmt::Result {
    let recourse = pncad::geom_core::Recourse(order.recourse());
    write!(f, "{}{order}. {recourse}", order.read.chain_at(loop_))
}

/// Why a preview, or one loop of it, could not be drawn in full.
///
/// Distinct from [`ProfilePreview::invalid`], which is a preview that
/// WAS drawn and did not validate: these are the failures of the
/// ladder itself — a field that is not a number or a path that is not
/// a program's shape, an expression that will not resolve, a walk the
/// lattice does not admit, a leg whose geometry has no answer. A
/// replay refusal whose loop still has a prefix to draw reaches a
/// surface inside that loop ([`Cut`]); the rest are `preview`'s `Err`.
#[derive(Clone, Debug)]
pub enum PreviewError {
    /// A loop did not lower ([`path_program`]'s refusals): a field
    /// is not a finite number, or a complete-loop verb sits inside a
    /// chain.
    Lowering(RecordedProgramError),
    /// A program expression did not resolve.
    Resolve {
        /// The failing slot.
        slot: SlotId,
        /// The evaluator's own refusal.
        source: pncad::document::EvalError,
        /// What the steps are read as.
        read: ReadAs,
    },
    /// The verbs are not a legal walk of the lattice — the tip was in
    /// `state` and `verb` is not well-typed there (`None` for a chain
    /// that simply ended without closing).
    Transition {
        /// Which loop refused.
        loop_: usize,
        /// Which step of it.
        step: usize,
        /// The tip's lattice state.
        state: TipState,
        /// The ill-typed verb, `None` for end-of-program.
        verb: Option<Verb>,
        /// The verb of the step before it, `None` at the first.
        after: Option<Verb>,
        /// What the steps are read as.
        read: ReadAs,
    },
    /// A loop replayed and one of the points it would be drawn
    /// through is not a place: a vertex whose own position is not a
    /// pair of finite numbers, or a bulged segment whose arc is not
    /// one — its radius, its swept angle, its centre, its start
    /// angle, or a point along it.
    ///
    /// **Separate from [`PreviewError::Geometry`]**, which carries the
    /// DRIVER's refusal about a leg somebody authored. This one is the
    /// flattener's own, about the picture rather than the profile: the
    /// loop replayed and validation may well have a verdict on it, and
    /// what has no answer is how to draw it.
    Unflattenable {
        /// Which loop could not be drawn.
        loop_: usize,
        /// The ordinal of the vertex that refused — its own
        /// position, or the segment leaving it. The loop's OWN
        /// vertex, not the authored step, because one step can
        /// contribute several and the flattener walks what replay
        /// produced.
        vertex: usize,
        /// What the steps are read as.
        read: ReadAs,
    },
    /// A leg's geometry refused — the driver's own refusal, always of a
    /// step the author wrote.
    Geometry {
        /// Which loop refused.
        loop_: usize,
        /// Which step of it.
        step: usize,
        /// Which refusal it is.
        kind: PathErrorKind,
        /// What the steps are read as.
        read: ReadAs,
        /// The driver's refusal, in its own words, kept to be told in
        /// the reader's notation.
        rendered: pncad::geom_core::Sentence,
    },
}

// A step order is said as evaluation says it ([`Order`]), in the words
// the row's menu shows.
impl core::fmt::Display for PreviewError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.tell(Notation::CANONICAL, f)
    }
}

impl Tell for PreviewError {
    fn tell(&self, notation: Notation, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Lowering(error) => write!(f, "{error}"),
            // The evaluator's refusal as the viewer writes a sentence:
            // its variables never by id (G4).
            Self::Resolve { slot, source, read } => {
                let source = crate::nodes::said(
                    // docless-speaker: admitted — a preview's resolve refusal: its numbers are
                    // variables of a scratch document of the resolver's own, which names none, so
                    // no document says them
                    &pncad::document::Said(source, pncad::document::Speaker::TAG).sentence(),
                );
                write!(f, "{}: {source}", slot.label(*read))
            }
            Self::Transition {
                loop_,
                step,
                state,
                verb,
                after,
                read,
            } => step_order(
                f,
                *loop_,
                Order {
                    step: *step,
                    state: *state,
                    verb: *verb,
                    after: *after,
                    read: *read,
                },
            ),
            Self::Unflattenable {
                loop_,
                vertex,
                read,
            } => write!(
                f,
                "{} vertex {vertex}: nothing there can be drawn — its \
                 position, or the radius, sweep, centre or points of the arc \
                 leaving it, is not a number",
                read.chain_at(loop_)
            ),
            Self::Geometry {
                loop_,
                step,
                read,
                rendered,
                ..
            } => {
                let of = read.chain_at(loop_);
                // A refusal about an earlier step than the one raising
                // it opens on the step it names, so it is not named twice.
                let names_its_step = rendered
                    .told_in(notation)
                    .to_string()
                    .starts_with(&format!("step {step}'s "));
                if names_its_step {
                    write!(f, "{of}: {}", rendered.told_in(notation))
                } else {
                    write!(f, "{of} step {step}: {}", rendered.told_in(notation))
                }
            }
        }
    }
}

impl core::error::Error for PreviewError {}

impl PreviewError {
    /// The loop this says is not closed, where that is what it says.
    #[must_use]
    pub fn not_closed(&self) -> Option<usize> {
        match self {
            Self::Transition {
                loop_, verb: None, ..
            } => Some(*loop_),
            _ => None,
        }
    }

    /// **Whether this refusal says only that a chain is unfinished** —
    /// the one spelling of that predicate, read by [`preview`] (which
    /// draws these as [`LoopEnd::Unfinished`] and every other replay refusal
    /// as [`LoopEnd::Refused`]) and by [`Self::tone`].
    ///
    /// **Unfinished is not wrong.** [`Self::Transition`] with no verb
    /// says only that a chain has no closing verb yet, which is the
    /// state every chain passes through while it is being written.
    /// Every other refusal blames something somebody actually wrote —
    /// a field that is not a number, an expression that will not
    /// resolve, an ill-typed verb, a leg with no geometry, a point
    /// whose numbers put it out of reach.
    #[must_use]
    pub fn is_unfinished(&self) -> bool {
        match self {
            Self::Transition { verb, .. } => verb.is_none(),
            Self::Lowering(_)
            | Self::Resolve { .. }
            | Self::Unflattenable { .. }
            | Self::Geometry { .. } => false,
        }
    }

    /// **How loud a surface draws this refusal** — read off the value,
    /// as [`PreviewHold::tone`] reads a drawn preview's.
    ///
    /// An unfinished chain ([`Self::is_unfinished`]) is
    /// [`Tone::Advisory`]: it reaches a surface as this value only as
    /// [`preview`]'s `Err`, when nothing before its tip draws, and a
    /// drawn one is advisory too ([`PreviewHold::tone`]) — the same
    /// state, so the same voice. Every other refusal is
    /// [`Tone::Actionable`].
    #[must_use]
    pub fn tone(&self) -> Tone {
        if self.is_unfinished() {
            Tone::Advisory
        } else {
            Tone::Actionable
        }
    }
}

/// **Replay the loops a form is holding and flatten them for
/// drawing.**
///
/// The SAME ladder evaluation runs on the profile — lower, resolve,
/// replay, validate — run for its geometry instead of for its
/// verdict, which is what makes the picture and the refusal one thing
/// rather than two that can disagree. A form that draws this and shows
/// what it refuses is showing what the node's evaluation will say.
///
/// `chord` is the display tolerance: how far a flattened arc may sag
/// from the arc it stands for, in metres. It is a δ and never an ε —
/// the loops themselves are exact, and this only decides how many
/// points are drawn along them.
///
/// **A chain that does not replay still draws what it can.** The
/// driver's contract is that a program is a loop, so a chain being
/// written fails its replay at the end-of-program arm, and one with a
/// step that does not work fails at that step. Either way the steps
/// before the failure are what an author looks at to see what to write
/// or change next. Nothing about the lattice is re-implemented to draw
/// them: every drawing is the driver's own replay of authored steps,
/// closed or open.
///
/// - An **unfinished** chain ([`PreviewError::is_unfinished`]) is drawn
///   as what its steps fix ([`Short`]) and ends
///   [`LoopEnd::Unfinished`]: every leg with both ends written, and
///   every fillet between two sides that both are. The last side,
///   while its fillet is pending, is drawn as far as its anchor and not
///   trimmed; the pending fillet and the missing close are not drawn.
///   At any tip but a leg end, or where the author's own last leg
///   closes the loop and only its spelling is unfinished, it carries the
///   end-of-program refusal naming the tip. Whether a close from there would work is
///   not asked.
/// - A chain **refused** at step `k` is drawn as the longest prefix
///   its own steps fix ([`Short`]) and ends
///   [`LoopEnd::Refused`] carrying the refusal, or, where the geometry
///   of the steps before `k` already stops the drawing, that one, which
///   the chain said before step `k` was written.
///
/// # Errors
///
/// [`PreviewError`], per arm — everything that leaves some loop with
/// nothing to draw: a lowering or resolve refusal; a refused or an
/// unfinished loop no prefix of which can be drawn; and a loop with a
/// point no picture can put anywhere ([`PreviewError::Unflattenable`],
/// the one refusal about the PICTURE rather than the profile).
///
/// Where several loops refuse, the one said is the first refusal of a
/// written step, whether or not its loop drew a prefix; else the first
/// loop with nothing to draw. A chain drawn unfinished, open or cut
/// short, is never the one said: unlike
/// [`ProfilePreview::hold`], which speaks for a drawn preview, this
/// names what could not be drawn. A refused step outranks an
/// unflattenable loop. A profile that replays and fails VALIDATION is
/// a success, carrying its refusal in [`ProfilePreview::invalid`].
pub fn preview(
    plane: SketchPlane<f64>,
    loops: &[Vec<Step<f64>>],
    tol: Tol,
    chord: f64,
) -> Result<ProfilePreview, PreviewError> {
    drawn((plane, ReadAs::Loops), loops, tol, chord).0
}

/// **[`preview`], and what the loops' fillet steps construct**, both
/// out of the one replay of each loop
/// ([`pncad::profile::path::program::replay_drawn_recording`]) whose
/// refusal the preview carries and whose record maps its legs.
///
/// The construction is drawn whether or not the preview is: a fillet
/// step whose fit refuses leaves what it was handed, and a chain
/// refused at its first leg has no prefix to draw but still has it.
///
/// Read as a path ([`ReadAs::Path`]), the one chain replays by the
/// path's own door: whole where it ends open at a leg end
/// ([`LoopEnd::Open`]), and refused where it closes. A path has no
/// validation to fail.
pub fn drawn(
    (plane, read): (SketchPlane<f64>, ReadAs),
    loops: &[Vec<Step<f64>>],
    tol: Tol,
    chord: f64,
) -> (Result<ProfilePreview, PreviewError>, Construction) {
    let resolved = match written_steps((loops, read), tol) {
        Ok(resolved) => resolved,
        Err(refused) => return (Err(refused), Construction::none(plane)),
    };
    let (replays, built): (Vec<_>, Vec<_>) = resolved
        .iter()
        .map(|steps| match read {
            ReadAs::Loops => {
                let (replayed, built) = replay_drawn_recording(steps, tol);
                (replayed.map(|(lp, by)| (Drawn::Loop(lp), by)), built)
            }
            ReadAs::Path => {
                let (replayed, built) = replay_open_drawn_recording(steps, tol);
                (replayed.map(|(path, by)| (Drawn::Path(path), by)), built)
            }
        })
        .unzip();
    let refused_corners = replays
        .iter()
        .filter_map(|replayed| replayed.as_ref().err())
        .flat_map(|refused| match &refused.kind {
            ReplayErrorKind::Path(source) => match source.refusal() {
                pncad::profile::PathError::NoCornerOfPair { corners, .. } => {
                    corners.iter().map(|c| c.at).collect()
                }
                // The turn refusal names its corner where the door
                // derived one before its turn gate (the arc door).
                pncad::profile::PathError::NoCornerForFillet {
                    reason:
                        PathNoCornerReason::TurnWithinTolerance {
                            corner: Some(at), ..
                        },
                    ..
                } => vec![*at],
                _ => Vec::new(),
            },
            ReplayErrorKind::Transition { .. } => Vec::new(),
        })
        .collect();
    (
        preview_replayed((plane, read), &resolved, replays, tol, chord),
        Construction {
            plane,
            steps: built.concat(),
            refused_corners,
        },
    )
}

/// **What a door's fillet steps construct**, on the plane its preview
/// is placed on: the sides each step's fit was handed and its answer,
/// as far as the replay reached them, and the corners its refusals
/// name.
#[derive(Clone, Debug)]
pub struct Construction {
    /// The plane the preview the steps belong to is placed on.
    pub plane: SketchPlane<f64>,
    /// Every loop's fillet steps, in loop order and then program order.
    pub steps: Vec<FilletConstruction<f64>>,
    /// Each corner a loop's refusal names ([`pncad::profile::CornerRefusal::at`],
    /// and a turn refusal's corner), in loop order and then the
    /// refusal's own.
    pub refused_corners: Vec<pncad::geom_core::Point2<f64>>,
}

impl Construction {
    /// Nothing constructed, on `plane`.
    #[must_use]
    pub fn none(plane: SketchPlane<f64>) -> Self {
        Self {
            plane,
            steps: Vec::new(),
            refused_corners: Vec::new(),
        }
    }
}

/// The loops written, lowered and resolved — the first half of
/// [`preview`]'s ladder.
fn written_steps(
    (loops, read): (&[Vec<Step<f64>>], ReadAs),
    tol: Tol,
) -> Result<Vec<Vec<Step<f64>>>, PreviewError> {
    let mut programs = Vec::with_capacity(loops.len());
    for steps in loops {
        programs.push(canonical(steps).map_err(PreviewError::Lowering)?.into());
    }
    // The LOOPS resolve, not a program: the plane a preview draws on
    // arrives as a placement ([`profile_plane`]). Nor a document: each
    // number is a variable minted for it in a scratch document of the
    // resolver's own.
    resolve_written_loops(&programs, tol).map_err(|fault| match fault {
        WrittenLoopFault::Resolve { slot, source } => PreviewError::Resolve { slot, source, read },
        // Steps at plain numbers read no name, and no trace.
        WrittenLoopFault::Refused(refusal) => {
            unreachable!("steps at plain numbers read no name, yet {refusal}")
        }
        WrittenLoopFault::Trace(refusal) => {
            unreachable!("steps at plain numbers read no trace, yet {refusal}")
        }
        WrittenLoopFault::Block { loop_, .. } => {
            unreachable!("steps lowered one loop each hold no block, yet loop {loop_} is one")
        }
    })
}

/// A replay of a whole chain with its record.
type Recorded = Result<(Drawn, ReplayStructure), ReplayError<f64>>;

/// [`preview`]'s drawing of loops already resolved, each beside its
/// replay.
fn preview_replayed(
    (plane, read): (SketchPlane<f64>, ReadAs),
    resolved: &[Vec<Step<f64>>],
    replays: Vec<Recorded>,
    tol: Tol,
    chord: f64,
) -> Result<ProfilePreview, PreviewError> {
    let mut loops: Vec<Drawn> = Vec::with_capacity(resolved.len());
    let mut ends: Vec<LoopEnd> = Vec::with_capacity(resolved.len());
    // Every refusal met, in loop order: the refused loops' and the
    // undrawable loops' alike, so the one said is chosen over all.
    let mut refusals: Vec<PreviewError> = Vec::new();
    let mut undrawn: Option<PreviewError> = None;
    // Which of each loop's steps drew its legs, read off the record of
    // the replay its drawing is ([`PreviewLoop::legs`]).
    let mut owners: Vec<Vec<usize>> = Vec::with_capacity(resolved.len());
    for (index, (steps, replayed)) in resolved.iter().zip(replays).enumerate() {
        let error = match replayed {
            Ok((replayed, structure)) => {
                ends.push(match &replayed {
                    Drawn::Loop(_) => LoopEnd::Closed,
                    Drawn::Path(_) => LoopEnd::Open,
                });
                loops.push(replayed);
                owners.push(leg_owners(&structure));
                continue;
            }
            Err(error) => error,
        };
        // What evaluation says of the chain too: where the steps before
        // the refused one already stop drawing, that is the first thing
        // wrong, and is said until it is changed.
        let short = Short::of(error, steps, tol);
        let unfinished = short.is_unfinished();
        let refused = replay_refusal(index, &short.refused);
        let drawn = short.prefix.map(|prefix| {
            let closes = prefix.drawn.closes();
            let cut = Cut {
                refusal: refused.clone(),
                closes,
            };
            let end = if unfinished {
                LoopEnd::Unfinished(Some(cut))
            } else {
                LoopEnd::Refused(cut)
            };
            (prefix.drawn, end, leg_owners(&prefix.structure))
        });
        match drawn {
            Some((replayed, end, legs)) => {
                if end.refusal().is_some() {
                    refusals.push(refused);
                }
                loops.push(replayed);
                ends.push(end);
                owners.push(legs);
            }
            None => {
                undrawn.get_or_insert_with(|| refused.clone());
                refusals.push(refused);
            }
        }
    }
    if let Some(first) = undrawn {
        return Err(refusals
            .into_iter()
            .find(|refused| !refused.is_unfinished())
            .unwrap_or(first));
    }
    let whole = ends.iter().all(LoopEnd::is_whole);
    let closed: Vec<bool> = ends.iter().map(LoopEnd::is_whole).collect();
    let refused = ends.iter().any(|end| matches!(end, LoopEnd::Refused(_)));
    let polylines = loops
        .iter()
        .zip(ends)
        .enumerate()
        .map(|(loop_, (lp, end))| {
            let (points, vertices) =
                flatten(&lp.vertices(), lp.arcs(), chord).map_err(|vertex| {
                    refusals
                        .first()
                        .cloned()
                        .unwrap_or(PreviewError::Unflattenable {
                            loop_,
                            vertex,
                            read,
                        })
                })?;
            let drawn_legs = if end.closes() {
                vertices.len()
            } else {
                vertices.len().saturating_sub(1)
            };
            let legs =
                Some(std::mem::take(&mut owners[loop_])).filter(|legs| legs.len() == drawn_legs);
            Ok(PreviewLoop {
                points,
                vertices,
                end,
                legs,
            })
        })
        .collect::<Result<Vec<_>, PreviewError>>()?;
    // Validation is a verdict on a profile the author has finished
    // writing: beside a loop only unfinished, the closed ones are held
    // to what stands whatever it becomes, as evaluation holds them.
    let invalid = if refused || read == ReadAs::Path {
        None
    } else {
        let (at, loops): (Vec<_>, Vec<_>) = (loops.into_iter().zip(&closed).enumerate())
            .filter_map(|(at, (lp, &closed))| match lp {
                Drawn::Loop(lp) if closed => Some((at, lp)),
                Drawn::Loop(_) | Drawn::Path(_) => None,
            })
            .unzip();
        // The loops are the replay's own construction, so validation
        // decides no arc's consistency checks (D1).
        let profile = ConstructedProfile::new(plane, loops);
        if whole {
            profile.validate(tol).err()
        } else {
            profile.wrong_among(&at, tol)
        }
    };
    Ok(ProfilePreview {
        plane,
        loops: polylines,
        invalid,
    })
}

/// **Which authored step drew each piece** a replay recorded
/// (`ReplayStructure::pieces`), so a fillet's arc and the sides it trims
/// are their own step's legs, and a circle's two halves are both its one
/// step's. [`PreviewLoop::legs`] keeps it only where it maps as many
/// legs as the drawing has.
fn leg_owners(structure: &ReplayStructure) -> Vec<usize> {
    structure.pieces.iter().map(|piece| piece.step).collect()
}

/// **Each loop's leg map as the preview of `loops` draws it**
/// ([`PreviewLoop::legs`]), one per loop; all `None` where the preview
/// refuses. The tests' reading: the app reads a drawing's own map.
#[cfg(test)]
pub(crate) fn leg_steps(loops: &[Vec<Step<f64>>], tol: Tol) -> Vec<Option<Vec<usize>>> {
    match preview(SketchPlane::xy(), loops, tol, LEG_MAP_CHORD) {
        Ok(drawn) => drawn.loops.into_iter().map(|lp| lp.legs).collect(),
        Err(_) => vec![None; loops.len()],
    }
}

/// The chord a loop is drawn at for its leg map alone: which step drew a
/// leg does not depend on how finely its arcs are drawn.
const LEG_MAP_CHORD: f64 = 1.0e-4;

/// **The step a point of a drawn loop is on**: the leg holding the
/// polyline segment that starts at point `segment` of `drawn`
/// ([`PreviewLoop::points`]), read through its own leg map
/// ([`PreviewLoop::legs`]); `None` where it has none.
#[must_use]
pub fn step_of_segment(drawn: &PreviewLoop, segment: usize) -> Option<usize> {
    let leg = drawn.vertices.iter().rposition(|&at| at <= segment)?;
    drawn.legs()?.get(leg).copied()
}

/// **The points of leg `leg` of `drawn`**: from its vertex to the
/// next, or back to the first for the leg that closes the loop.
#[must_use]
pub fn leg_points(drawn: &PreviewLoop, leg: usize) -> Vec<[f64; 2]> {
    let Some(&from) = drawn.vertices.get(leg) else {
        return Vec::new();
    };
    match drawn.vertices.get(leg + 1) {
        Some(&to) => drawn.points[from..=to].to_vec(),
        None => drawn.points[from..]
            .iter()
            .chain(drawn.points.first())
            .copied()
            .collect(),
    }
}

/// **Each step's own point on its drawn loop**, the place its number is
/// drawn: where a step that draws legs ends (the end of its last leg),
/// the point a `start` or an `at` binds, and for a step that binds only a heading
/// or a joint (`head at angle`, `continue smoothly`, …) the tip it acts
/// at — the point of the step before it. A step before any point is
/// bound has none. Read through the drawing's own leg map
/// ([`PreviewLoop::legs`]): a drawing with none numbers no step.
#[must_use]
pub fn step_points(steps: &[Step<f64>], drawn: &PreviewLoop) -> Vec<(usize, [f64; 2])> {
    let Some(legs) = drawn.legs() else {
        return Vec::new();
    };
    let count = drawn.vertices.len();
    let mut tip: Option<[f64; 2]> = None;
    let mut out = Vec::with_capacity(steps.len());
    for (place, step) in steps.iter().enumerate() {
        let last_leg = legs.iter().rposition(|&owner| owner == place);
        tip = match (last_leg, step) {
            (Some(leg), _) if count > 0 => Some(drawn.points[drawn.vertices[(leg + 1) % count]]),
            (_, Step::Start(point) | Step::At(point)) => Some([point.x, point.y]),
            _ => tip,
        };
        if let Some(point) = tip {
            out.push((place, point));
        }
    }
    out
}

/// **One committed outline, flattened for drawing**: a profile, or a
/// datum's square (D10 `[placement.datums]`) — the node it is, the
/// plane it is drawn on where the picture shows it, and its loops.
#[derive(Clone, Debug)]
pub struct CommittedOutline {
    /// The profile or datum node this draws.
    pub node: RecipeNodeId,
    /// The plane the landed value is on — the VALUE's, not a second
    /// lookup of the frame the node names, for
    /// [`ProfilePreview::plane`]'s reason — carried to where the picture
    /// shows its space ([`committed`]).
    pub plane: SketchPlane<f64>,
    /// One polyline per loop, in the value's canonical order (outer
    /// first). A validated profile's every one ends `LoopEnd::Closed`:
    /// it has no open chain. A stand-in's loops are in the order its
    /// refusal counts them, a loop cut short drawn open, and a loop with
    /// nothing drawn left out ([`StandIn`]). A datum's square closes and
    /// its two axes do not, all at a unit half side ([`ShownDatum`]).
    pub loops: Vec<PreviewLoop>,
    /// **What it draws** ([`OutlineDrawing`]): a profile's validated
    /// loops, a failed profile's stand-in, or a datum's square — what a
    /// pick of it is, and what each reader does with it.
    pub kind: OutlineDrawing,
    /// The picture this drawing is in — the space of the node's own, or
    /// the one a copy showing it is drawn in, or a free profile's own:
    /// what its display frame and a space's hide are read off
    /// ([`crate::display::DisplayView::outline`]).
    pub frame: crate::display::FrameKey,
    /// The copy whose motion carries this drawing into the space of
    /// `frame` — the outermost of the copies showing it
    /// ([`crate::world::Showing`]) — `None` where its space is drawn
    /// itself: what the placement
    /// editor's carry of that copy is read off, as for the copy's body
    /// ([`crate::display::DisplayView::outline`]).
    pub copy: Option<RecipeNodeId>,
}

/// **What a committed outline draws** ([`CommittedOutline::kind`]).
#[derive(Clone, Debug)]
pub enum OutlineDrawing {
    /// The node's value whole: a profile's validated loops, or a path's
    /// legs.
    Whole(ReadAs),
    /// A failed profile or path, standing in as the loops it wrote ([`StandIn`]).
    StandIn(StandIn),
    /// A profile only unfinished (`Evaluation::unfinished`), drawn as
    /// far as its loops go: its mark's places are where they stop, and
    /// are no failure's.
    Unfinished(StandIn),
    /// A datum's square (D10 `[placement.datums]`), its loops at a unit
    /// half side ([`ShownDatum`]): a pick of it is
    /// [`crate::pickindex::PickedKind::Datum`].
    Datum,
}

/// **What the landed evaluation's profiles came to as drawings**: the
/// ones that flattened, and the ones that did not.
///
/// A value rather than a bare list because a profile left out of the
/// picture looks exactly like a document without it, so a caller
/// holding the drawings is handed the refusals too.
#[derive(Clone, Debug, Default)]
pub struct CommittedProfiles {
    /// One per profile node drawn, in document order.
    pub drawn: Vec<CommittedOutline>,
    /// The profile nodes whose validated value, or whose kept loops
    /// where it failed, have a point the flattener cannot draw
    /// ([`PreviewError::Unflattenable`]'s case), in document order. Drawn not at all rather than with that leg
    /// missing: a loop drawn without one of its legs is a shape the
    /// document does not have.
    pub undrawn: Vec<RecipeNodeId>,
}

/// **Every profile of the landed evaluation**, flattened at `chord` —
/// the picture of a committed profile, drawn from the same value the
/// features built on it consume, or where it failed from the loops the
/// evaluation kept beside its refusal.
///
/// Walks the document's live nodes in order. The NODE says it is a
/// profile and the EVALUATION says what it came to: a profile node
/// whose resolve, replay or validation refused is drawn as the loops
/// the evaluation kept beside its refusal ([`StandIn`]), never a replay
/// of the program here; one with no value and no loops kept (poisoned,
/// or never reached) draws nothing, and the graph's badge says why.
///
/// `except` is the profile the editor is EDITING, if any: the editor draws
/// its own replay of the node in the preview lane, and a loop drawn
/// both as it was committed and as it is being changed would show two
/// shapes where there is one.
///
/// Each datum is drawn too ([`datum_drawing`]), as a display aid. A
/// profile or datum in a space the picture shows only through copies
/// ([`crate::world::shown_spaces`]) is drawn where each copy shows it,
/// as the bodies of that space are: one drawing per copy, carried by
/// the copy's motion ([`shown_placings`]). The viewport draws and the
/// pick index measures these same drawings.
pub fn committed(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    chord: f64,
    except: Option<RecipeNodeId>,
) -> CommittedProfiles {
    let mut out = CommittedProfiles::default();
    let shown = crate::world::shown_spaces(doc, &crate::world::RunStanding::of(evaluation));
    for node in doc.ids() {
        if Some(node) == except {
            continue;
        }
        let kind = doc.node(node).and_then(crate::world::outline_kind);
        let drawn = match kind {
            Some(crate::world::OutlineKind::Datum) => match datum_drawing(doc, evaluation, node) {
                Some(drawn) => drawn,
                None => continue,
            },
            Some(crate::world::OutlineKind::Steps) => match drawing(doc, evaluation, chord, node) {
                Some(Ok(drawn)) => drawn,
                Some(Err(())) => {
                    out.undrawn.push(node);
                    continue;
                }
                None => continue,
            },
            None => continue,
        };
        for (space, copy, placing) in shown_placings(doc, evaluation, &shown, doc.node_space(node))
        {
            let Ok(frame) = placing.compose(drawn.plane.frame()) else {
                continue;
            };
            out.drawn.push(CommittedOutline {
                plane: SketchPlane::from_frame(frame),
                frame: crate::display::FrameKey::drawn(space, node),
                copy,
                ..drawn.clone()
            });
        }
    }
    out
}

/// **The picture an edit preview of `node` is drawn in**: its own
/// space's, or a free profile's own ([`crate::display::FrameKey`]) — the
/// key the preview is carried by through
/// [`crate::display::DisplayView::outline_map`], as its committed
/// drawing is, so opening the edit leaves the outline where it was
/// drawn.
pub fn edited_frame(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> crate::display::FrameKey {
    crate::display::FrameKey::drawn(doc.node_space(node), node)
}

/// **`plane` carried by the display map `map`** — the plane a drawing
/// on `plane` stands on once [`crate::display::DisplayView::outline_map`]
/// moves it — or `plane` itself under none.
pub fn carried_plane(
    plane: SketchPlane<f64>,
    map: Option<pncad::geom_core::RigidMotion<f64>>,
) -> SketchPlane<f64> {
    let Some(map) = map else {
        return plane;
    };
    SketchPlane::from_frame(plane.frame().carried_by(map))
}

/// One place the picture shows a space ([`shown_placings`]).
pub(crate) type ShownAt = (
    Option<pncad::document::VarId>,
    Option<RecipeNodeId>,
    pncad::geom_core::RigidMotion<f64>,
);

/// **Where the picture shows the space `space`**
/// ([`crate::world::showings`]), each with the outermost copy carrying
/// a drawing there and the motion it is carried by: the copies' motions
/// composed, the outermost first.
fn shown_placings(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    shown: &std::collections::BTreeSet<pncad::document::VarId>,
    space: Option<pncad::document::VarId>,
) -> Vec<ShownAt> {
    let identity = pncad::geom_core::RigidMotion::identity;
    crate::world::showings(doc, shown, space)
        .into_iter()
        .filter_map(|showing| {
            let motion = showing
                .through
                .iter()
                .rev()
                .try_fold(identity(), |outer, &copy| {
                    let motion = evaluation
                        .value(copy)
                        .and_then(|value| value.motion)
                        .unwrap_or_else(identity);
                    outer.compose(motion).ok()
                })?;
            Some((showing.space, showing.through.last().copied(), motion))
        })
        .collect()
}

/// **Half the side of the square a datum is drawn as, in PIXELS**, at
/// its origin's depth: a display aid's size, the screen's and not the
/// document's, for [`TIP_MARK_PX`]'s reason — a datum sized in metres is
/// a speck beside a large part and swamps a small one.
pub const DATUM_HALF_PX: f64 = 36.0;

/// **Half the side of a datum's square where no view sizes it**, metres:
/// what a reader with no camera ([`crate::display::DisplayView::screen`]
/// unset) draws and measures it at, so a datum is never invisible for
/// want of a view.
pub const DATUM_HALF_UNSEEN: f64 = 0.01;

/// **A datum's picture** (D10 `[placement.datums]`), a display aid in
/// its space: its xy plane as a square about its origin, its x and y
/// axes across it, drawn on the plane its frame is, at a half side of
/// one metre — the unit [`ShownDatum::sized`] scales to
/// [`DATUM_HALF_PX`] on screen, for the viewport and the pick index
/// alike. `None` for a node with no datum value; [`committed`] asks it
/// of a datum ([`crate::world::outline_kind`]).
fn datum_drawing(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    node: RecipeNodeId,
) -> Option<CommittedOutline> {
    let pncad::document::ValuePayload::Datum(datum) = &evaluation.value(node)?.payload else {
        return None;
    };
    let frame = datum.frame();
    let h = 1.0;
    let open = |points: Vec<[f64; 2]>| {
        let vertices = (0..points.len()).collect();
        PreviewLoop::unmapped(points, vertices, LoopEnd::Unfinished(None))
    };
    let square = PreviewLoop::unmapped(
        vec![[-h, -h], [h, -h], [h, h], [-h, h]],
        vec![0, 1, 2, 3],
        LoopEnd::Closed,
    );
    Some(CommittedOutline {
        node,
        plane: SketchPlane::from_frame(*frame),
        loops: vec![
            square,
            open(vec![[0.0, 0.0], [h, 0.0]]),
            open(vec![[0.0, 0.0], [0.0, h]]),
        ],
        kind: OutlineDrawing::Datum,
        frame: crate::display::FrameKey::drawn(doc.node_space(node), node),
        copy: None,
    })
}

/// **A datum's drawing as the picture shows it, before it is sized**:
/// its loops and its z axis in world coordinates at a unit half side,
/// carried as `display` carries its space ([`shown_datum`]), and its
/// origin carried the same way. A display map is rigid, so the carried
/// drawing is still the unit one about the carried origin.
#[derive(Clone, Debug)]
pub struct ShownDatum {
    /// The datum's origin, where the picture shows it.
    pub origin: Point3<f64>,
    /// The square, the x and y axes, and the z axis standing off the
    /// plane, at a unit half side about [`ShownDatum::origin`].
    pub unit: Vec<Vec<Point3<f64>>>,
}

impl ShownDatum {
    /// **The drawing at [`DATUM_HALF_PX`] on screen**: every point
    /// scaled about the origin by what that many pixels measure at the
    /// origin's depth ([`crate::screen::View::screen_metres_at`]); at
    /// [`DATUM_HALF_UNSEEN`] without a view, or where the view lends the
    /// origin no length.
    pub fn sized(&self, view: Option<crate::screen::View>) -> Vec<Vec<Point3<f64>>> {
        let half = view
            .and_then(|view| view.screen_metres_at(self.origin, DATUM_HALF_PX))
            .unwrap_or(DATUM_HALF_UNSEEN);
        let at = self.origin;
        self.unit
            .iter()
            .map(|lp| lp.iter().map(|&p| at + (p - at) * half).collect())
            .collect()
    }
}

/// **A datum's drawing as `display` shows it** ([`ShownDatum`]), or
/// `None` where `display` hides it. `drawing` is a datum's
/// [`CommittedOutline`]; its z axis is drawn twice its half side.
pub fn shown_datum(
    drawing: &CommittedOutline,
    display: &crate::display::DisplayView,
) -> Option<ShownDatum> {
    let frame = drawing.plane.frame();
    let origin = frame.origin();
    let mut unit: Vec<Vec<Point3<f64>>> = drawing
        .loops
        .iter()
        .map(|lp| lp.drawn_on(&drawing.plane))
        .collect();
    unit.push(vec![origin, origin + frame.linear().c2 * 2.0]);
    let shown = |polylines: &[Vec<Point3<f64>>]| {
        display
            .outline(drawing.node, drawing.frame, drawing.copy, polylines)
            .map(std::borrow::Cow::into_owned)
    };
    let origin = *shown(&[vec![origin]])?.first()?.first()?;
    Some(ShownDatum {
        origin,
        unit: shown(&unit)?,
    })
}

/// **A revolve's axis as the picture shows it** — a display aid drawn
/// while the revolve or the profile it reads is the selection
/// ([`revolve_axes`]): the axis the node's `axis` output answers, on the
/// profile's plane where each drawing of the profile stands, spanning
/// the profile's extent along it, and the way the revolve turns about it.
#[derive(Clone, Debug)]
pub struct RevolveAxis {
    /// The axis's two ends, world: tail, then head along its direction.
    pub ends: [Point3<f64>; 2],
    /// The profile's plane's normal there, world: square to the axis.
    pub normal: pncad::geom_core::Vec3<f64>,
    /// Whether the revolve turns right-handed about the axis's
    /// direction: the sign of its angle as it evaluates (the kernel
    /// turns a positive angle right-handed, `sweep::revolve`),
    /// right-handed where the angle has no one value.
    pub right_handed: bool,
}

/// How long a revolve axis's dash is, in PIXELS; its gaps and its dot
/// are fractions of it ([`RevolveAxis::polylines`]).
pub const AXIS_DASH_PX: f64 = 14.0;

/// The radius of the arrow drawn around a revolve axis, in PIXELS.
pub const AXIS_TURN_PX: f64 = 9.0;

/// The most dashes a revolve axis is drawn with: past it, zoomed in on
/// a long axis, the dashes lengthen instead of multiplying.
pub const AXIS_DASHES_MAX: u32 = 256;

/// **An arrowhead's two barbs at `tip`**, `size` long, pointing along
/// the unit `along` and spread across the unit `across`: the one
/// arrowhead every display aid draws — a step's heading mark, a revolve
/// axis's head and its turn.
pub(crate) fn arrowhead(
    tip: Point3<f64>,
    along: pncad::geom_core::Vec3<f64>,
    across: pncad::geom_core::Vec3<f64>,
    size: f64,
) -> [[Point3<f64>; 2]; 2] {
    [1.0, -1.0].map(|side| {
        [
            tip,
            tip - along * (0.8 * size) + across * (side * 0.45 * size),
        ]
    })
}

impl RevolveAxis {
    /// **The drawing's polylines, sized against `view`**: the axis as a
    /// dash-dot line with an arrowhead at its head, and three quarters
    /// of a circle about its head with an arrowhead the way the revolve
    /// turns. Empty without a view, or where the view lends the axis no
    /// length.
    pub fn polylines(&self, view: Option<crate::screen::View>) -> Vec<Vec<Point3<f64>>> {
        let [tail, head] = self.ends;
        let (d, length) = (head - tail).direction_and_length();
        let Some(px) = view.and_then(|view| view.screen_metres_at(head, 1.0)) else {
            return Vec::new();
        };
        if !(length.is_finite() && length > 0.0) {
            return Vec::new();
        }
        let (n, _) = self.normal.direction_and_length();
        let p = n.cross(d);
        let mut out = Vec::new();
        // Dash, gap, dot, gap, along the axis from its tail, at most
        // `AXIS_DASHES_MAX` periods of it.
        let dash = AXIS_DASH_PX * px;
        let period = dash * (1.0 + 0.3 + 0.12 + 0.3);
        let stretch = (length / (period * f64::from(AXIS_DASHES_MAX))).max(1.0);
        let (dash, period) = (dash * stretch, period * stretch);
        let (gap, dot) = (dash * 0.3, dash * 0.12);
        for k in 0..AXIS_DASHES_MAX {
            let t = period * f64::from(k);
            if t >= length {
                break;
            }
            let end = (t + dash).min(length);
            out.push(vec![tail + d * t, tail + d * end]);
            let dot_at = end + gap;
            if dot_at < length {
                out.push(vec![
                    tail + d * dot_at,
                    tail + d * (dot_at + dot).min(length),
                ]);
            }
        }
        out.extend(arrowhead(head, d, p, AXIS_DASH_PX * px * 0.75).map(Vec::from));
        // The turn: right-handed about `d` runs from `p` toward `n`.
        let r = AXIS_TURN_PX * px;
        let sense = if self.right_handed { 1.0 } else { -1.0 };
        let at = |theta: f64| {
            let (sin, cos) = pncad::geom_core::Real::sin_cos(theta);
            head + (p * cos + n * sin) * r
        };
        let sweep = 1.5 * std::f64::consts::PI;
        let legs = 24;
        out.push(
            (0..=legs)
                .map(|k| at(sense * sweep * f64::from(k) / f64::from(legs)))
                .collect(),
        );
        let theta = sense * sweep;
        let end = at(theta);
        let (sin, cos) = pncad::geom_core::Real::sin_cos(theta);
        let tangent = (p * -sin + n * cos) * sense;
        let radial = p * cos + n * sin;
        out.extend(arrowhead(end, tangent, radial, r * 0.75).map(Vec::from));
        out
    }
}

/// **The revolve axes drawn while `selected` is the selection**: the
/// selected revolve's, or, for a selected profile, each revolve's that
/// reads it — one per place the picture draws the profile
/// ([`committed`]'s drawings of it), as `display` shows the profile's
/// outline there ([`crate::display::DisplayView::outline`]: none where it
/// is hidden, carried where it is moved). The axis is the revolve's `axis` output,
/// read against `evaluation` ([`editor_core::eval::bound_pose`]); a
/// revolve whose axis has no value draws nothing, which a revolve over
/// a failed profile is: it is poisoned, and answers no axis, while its
/// profile stands in as the loops it wrote.
pub fn revolve_axes(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    selected: RecipeNodeId,
    display: &crate::display::DisplayView,
    chord: f64,
    tol: Tol,
) -> Vec<RevolveAxis> {
    let revolves: Vec<RecipeNodeId> = match doc.node(selected) {
        Some(Node::Revolve { .. }) => vec![selected],
        Some(Node::Profile(_)) => {
            let Some(read) = doc.output(selected, 0) else {
                return Vec::new();
            };
            doc.ids()
                .into_iter()
                .filter(|&id| {
                    matches!(doc.node(id), Some(Node::Revolve { profile, .. }) if *profile == read)
                })
                .collect()
        }
        _ => return Vec::new(),
    };
    revolves
        .into_iter()
        .flat_map(|revolve| revolve_axis(doc, evaluation, revolve, display, chord, tol))
        .collect()
}

/// [`revolve_axes`]' drawings of one revolve's axis.
fn revolve_axis(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    revolve: RecipeNodeId,
    display: &crate::display::DisplayView,
    chord: f64,
    tol: Tol,
) -> Vec<RevolveAxis> {
    use pncad::document::pose::PoseValue;
    let read = || -> Option<_> {
        let node = doc.node(revolve)?;
        let Node::Revolve { profile, .. } = node else {
            return None;
        };
        let (profile, _) = doc.defined_by(*profile)?;
        // The revolve's one axis-kind output.
        let port = node.outputs().iter().position(|port| {
            port.kind == pncad::document::PortKind::Of(pncad::document::VarKind::Axis)
        })?;
        let axis = doc.output(revolve, u8::try_from(port).ok()?)?;
        let PoseValue::Axis(line) = editor_core::eval::bound_pose(
            doc,
            evaluation,
            pncad::document::OperandSlot::Axis,
            axis,
            tol,
        )
        .ok()?
        else {
            return None;
        };
        Some((profile, line))
    };
    let Some((profile, line)) = read() else {
        return Vec::new();
    };
    let right_handed = revolve_angle(doc, revolve).is_none_or(|angle| angle >= 0.0);
    let Some(Ok(drawn)) = drawing(doc, evaluation, chord, profile) else {
        return Vec::new();
    };
    // The axis and the drawing both stand in the profile's space, the
    // drawing on the frame the profile is drawn on ([`drawn_plane`]).
    let (foot, dir) = (line.foot(), line.dir().get());
    let Some([tail, head]) = beside(&drawn, foot, dir) else {
        return Vec::new();
    };
    // The tail, the head, and the tail stood off along the plane's
    // normal: three points each drawing carries as it carries the
    // profile's outline, the normal read back off the carried pair.
    let marked = [vec![tail, head, tail + drawn.plane.normal().get()]];
    let shown = crate::world::shown_spaces(doc, &crate::world::RunStanding::of(evaluation));
    shown_placings(doc, evaluation, &shown, doc.node_space(profile))
        .into_iter()
        .filter_map(|(space, copy, placing)| {
            let placed = marked.clone().map(|lp| {
                lp.into_iter()
                    .map(|p| placing.transform_point(p))
                    .collect::<Vec<_>>()
            });
            let key = crate::display::FrameKey::drawn(space, profile);
            let carried = display.outline(profile, key, copy, &placed)?;
            let [tail, head, off] = carried.first()?[..] else {
                return None;
            };
            Some(RevolveAxis {
                ends: [tail, head],
                normal: off - tail,
                right_handed,
            })
        })
        .collect()
}

/// **The stretch of the line through `foot` along the unit `dir` that is
/// drawn beside `drawn`**: the span of its points along the line, and a
/// margin past each end. `None` for a drawing with no points.
fn beside(
    drawn: &CommittedOutline,
    foot: Point3<f64>,
    dir: pncad::geom_core::Vec3<f64>,
) -> Option<[Point3<f64>; 2]> {
    let (lo, hi) = drawn
        .loops
        .iter()
        .flat_map(|lp| lp.points.iter().copied())
        .map(|[x, y]| (drawn.plane.to_world(Point2::new(x, y)) - foot).dot(dir))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| {
            (lo.min(t), hi.max(t))
        });
    let margin = 0.15 * (hi - lo);
    (lo <= hi).then(|| [foot + dir * (lo - margin), foot + dir * (hi + margin)])
}

/// **The lines of `profile` as an axis pick draws them**: at each place
/// the picture shows the profile, a polyline a line, in the order
/// [`crate::axispick::candidates`] lists them — each piece of the
/// validated value, then its x and its y axis, drawn beside it
/// ([`beside`]). Carried as the outline is, and drawn though the profile
/// or its space is hidden: they are what is being picked. Empty for a
/// profile with no value.
#[must_use]
pub fn profile_lines(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    profile: RecipeNodeId,
    display: &crate::display::DisplayView,
    chord: f64,
) -> Vec<Vec<Vec<Point3<f64>>>> {
    let Some(Ok(drawn)) = drawing(doc, evaluation, chord, profile) else {
        return Vec::new();
    };
    if !matches!(drawn.kind, OutlineDrawing::Whole(ReadAs::Loops)) {
        return Vec::new();
    }
    let mut lines: Vec<Vec<Point3<f64>>> = drawn
        .loops
        .iter()
        .flat_map(|lp| (0..lp.vertices.len()).map(|leg| leg_points(lp, leg)))
        .map(|leg| {
            leg.into_iter()
                .map(|[x, y]| drawn.plane.to_world(Point2::new(x, y)))
                .collect()
        })
        .collect();
    let frame = drawn.plane.frame();
    for dir in [frame.u(), frame.v()] {
        lines.push(beside(&drawn, frame.origin(), dir.get()).map_or_else(Vec::new, Vec::from));
    }
    let shown = crate::world::shown_spaces(doc, &crate::world::RunStanding::of(evaluation));
    shown_placings(doc, evaluation, &shown, doc.node_space(profile))
        .into_iter()
        .map(|(space, copy, placing)| {
            let map = display.outline_map(crate::display::FrameKey::drawn(space, profile), copy);
            let carry = |p: Point3<f64>| {
                let p = placing.transform_point(p);
                map.map_or(p, |map| map.transform_point(p))
            };
            lines
                .iter()
                .map(|line| line.iter().map(|&p| carry(p)).collect())
                .collect()
        })
        .collect()
}

/// **The first place the picture shows the profile `first`**
/// ([`shown_placings`]), where a loft that starts at it is drawn to be
/// matched; `None` where the picture shows it nowhere.
pub(crate) fn first_shown(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    first: RecipeNodeId,
) -> Option<ShownAt> {
    let shown = crate::world::shown_spaces(doc, &crate::world::RunStanding::of(evaluation));
    shown_placings(doc, evaluation, &shown, doc.node_space(first))
        .into_iter()
        .next()
}

/// **How the picture carries a loft that starts at the profile `first`**:
/// from the first section's own coordinates, which the loft is built in,
/// to where the first place that shows that section draws them
/// ([`first_shown`]), a display move included. `None` where the profile has
/// no value, or the picture shows it nowhere.
#[must_use]
pub fn loft_carry(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    first: RecipeNodeId,
    display: &crate::display::DisplayView,
) -> Option<impl Fn(Point3<f64>) -> Point3<f64> + use<>> {
    let ValuePayload::Profile(value) = &evaluation.value(first)?.payload else {
        return None;
    };
    let onto = value.drawn_frame().copied();
    let (space, copy, placing) = first_shown(doc, evaluation, first)?;
    let map = display.outline_map(crate::display::FrameKey::drawn(space, first), copy);
    Some(move |p| {
        let p = placing.transform_point(onto.map_or(p, |onto| onto.transform_point(p)));
        map.map_or(p, |map| map.transform_point(p))
    })
}

/// **The sections of a loft where it stands them**, a section a list of
/// sides, loop by loop ([`crate::loftmatch::Side`]): `planes` are theirs in
/// the first section's own coordinates ([`crate::loftmatch::Tried`]), and
/// [`loft_carry`] takes them into the picture.
/// `None` until every one of `profiles` has a value to draw and a plane,
/// and where the picture shows the first nowhere.
///
/// Drawn at the first place the picture shows the first section
/// ([`first_shown`]): a point picked there is the same point of the loft
/// wherever a copy shows it.
#[must_use]
pub fn loft_sections(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    profiles: &[RecipeNodeId],
    planes: &[pncad::geom_core::RigidMotion<f64>],
    display: &crate::display::DisplayView,
    chord: f64,
) -> Option<Vec<Vec<crate::loftmatch::Side>>> {
    if planes.len() != profiles.len() {
        return None;
    }
    let value_of = |profile| match &evaluation.value(profile)?.payload {
        ValuePayload::Profile(value) => Some(value),
        _ => None,
    };
    let into = loft_carry(doc, evaluation, *profiles.first()?, display)?;
    profiles
        .iter()
        .zip(planes)
        .map(|(&profile, &plane)| {
            let pieces = &value_of(profile)?.pieces;
            let drawn = drawing(doc, evaluation, chord, profile)?.ok()?;
            let plane = SketchPlane::from_frame(plane);
            let carry = |[x, y]: [f64; 2]| into(plane.to_world(Point2::new(x, y)));
            Some(
                drawn
                    .loops
                    .iter()
                    .enumerate()
                    .flat_map(|(loop_, lp)| (0..lp.vertices.len()).map(move |leg| (loop_, lp, leg)))
                    .map(|(loop_, lp, leg)| crate::loftmatch::Side {
                        loop_,
                        vertex: pieces
                            .vertex(loop_, leg)
                            .and_then(|vertex| vertex.piece().drawn()),
                        piece: pieces.edge(loop_, leg).and_then(|edge| edge.drawn()),
                        reversed: pieces.reversed.get(loop_).copied().unwrap_or_default(),
                        points: leg_points(lp, leg).into_iter().map(carry).collect(),
                    })
                    .collect(),
            )
        })
        .collect()
}

/// **A revolve's angle as it evaluates** under the document's
/// variables ([`crate::props::formula_row`]), radians; `None` where it
/// has no one value.
pub(crate) fn revolve_angle(doc: &Doc<ProfileProgram>, revolve: RecipeNodeId) -> Option<f64> {
    let expr = doc.slot_expansion(revolve, SlotId::RevolveAngle)?;
    let row = crate::props::formula_row(
        doc,
        (SlotId::RevolveAngle, pncad::document::Dimension::Angle),
        String::new(),
        &expr,
    );
    match row.value.ok()?.one()? {
        crate::props::SlotValue::Continuous(angle) => Some(angle),
        crate::props::SlotValue::Count(_) => None,
    }
}

/// **The plane a profile's loops stand on in its space**: its own `xy`
/// ([`profile_plane`]) carried by the frame it is drawn on, where it is
/// drawn on one (a face's chart, a datum:
/// [`editor_core::eval::ProfileValue::drawn_frame`]); `Err` for a
/// frame that does not compose.
fn on_its_frame(
    profile: &editor_core::eval::ProfileValue<f64>,
) -> Result<SketchPlane<f64>, pncad::geom_core::RigidMotionError> {
    framed(*profile.validated.plane(), profile.drawn_frame())
}

/// **`plane` carried by the frame a profile is drawn on**, where it is
/// drawn on one: the one composition [`on_its_frame`] and
/// [`written_plane`] read.
fn framed(
    plane: SketchPlane<f64>,
    frame: Option<&pncad::geom_core::RigidMotion<f64>>,
) -> Result<SketchPlane<f64>, pncad::geom_core::RigidMotionError> {
    frame.map_or(Ok(plane), |frame| {
        frame.compose(plane.frame()).map(SketchPlane::from_frame)
    })
}

/// **The plane `node`'s loops are drawn on in its space**
/// ([`on_its_frame`]), which an edit preview of it is drawn on too. A
/// free profile stands on its own `xy` ([`profile_plane`]) whatever its
/// value says; a profile drawn on a frame stands where its value puts
/// it, or where it failed where the evaluation kept the loops it wrote
/// ([`written_plane`]), and with neither — its frame refused, or no run
/// of it landed — on no plane anything here can name: `None`, so
/// nothing is drawn rather than a drawing on its space's `xy`, off its
/// face.
pub fn drawn_plane(
    doc: &Doc<ProfileProgram>,
    evaluation: Option<&Evaluation<f64>>,
    node: RecipeNodeId,
) -> Option<SketchPlane<f64>> {
    let value = evaluation
        .and_then(|evaluation| evaluation.value(node))
        .and_then(|value| match &value.payload {
            ValuePayload::Profile(profile) => Some(profile),
            _ => None,
        });
    let written = evaluation.and_then(|evaluation| evaluation.written(node));
    match (value, written) {
        (Some(profile), _) => on_its_frame(profile).ok(),
        (None, Some(written)) => written_plane(written).ok(),
        (None, None) => crate::world::is_free_outline(doc, node).then(profile_plane),
    }
}

/// **The plane a failed profile's kept loops stand on in its space**:
/// its own `xy` carried by the frame it was drawn on, where it was drawn
/// on one ([`WrittenLoops::frame`]); `Err` for a frame that does not
/// compose.
fn written_plane(
    written: &WrittenLoops,
) -> Result<SketchPlane<f64>, pncad::geom_core::RigidMotionError> {
    framed(profile_plane(), written.frame.as_ref())
}

/// `node`'s drawing: its validated loops, or for a profile that failed
/// the loops it wrote standing in for it ([`stand_in_drawing`]); `None`
/// for a node with neither, `Err` for one whose loops cannot be
/// flattened. [`committed`] asks it of a profile
/// ([`crate::world::outline_kind`]).
fn drawing(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    chord: f64,
    node: RecipeNodeId,
) -> Option<Result<CommittedOutline, ()>> {
    let Some(value) = evaluation.value(node) else {
        let written = evaluation.written(node)?;
        let kind: fn(StandIn) -> OutlineDrawing = if evaluation.unfinished(node) {
            OutlineDrawing::Unfinished
        } else {
            OutlineDrawing::StandIn
        };
        return stand_in_drawing((doc, node), written, kind, chord);
    };
    let profile = match &value.payload {
        ValuePayload::Profile(profile) => profile,
        ValuePayload::Path(value) => {
            let path = Drawn::Path(value.chain.clone());
            let flat = flatten(&path.vertices(), path.arcs(), chord);
            return Some(match flat {
                Ok((points, vertices)) => Ok(CommittedOutline {
                    node,
                    plane: profile_plane(),
                    loops: vec![PreviewLoop::unmapped(points, vertices, LoopEnd::Open)],
                    kind: OutlineDrawing::Whole(ReadAs::Path),
                    frame: crate::display::FrameKey::drawn(doc.node_space(node), node),
                    copy: None,
                }),
                Err(_) => Err(()),
            });
        }
        _ => return None,
    };
    let Ok(plane) = on_its_frame(profile) else {
        return Some(Err(()));
    };
    let loops = profile
        .validated
        .loops()
        .map(|lp| {
            let arcs = lp.segments().iter().map(|s| match s.kind {
                pncad::profile::SegmentKind::Line { .. } => None,
                pncad::profile::SegmentKind::Arc { arc, .. } => Some(Curved::Arc(arc)),
                pncad::profile::SegmentKind::Ellipse { ellipse, .. } => {
                    Some(Curved::Ellipse(ellipse))
                }
            });
            flatten(lp.vertices(), arcs, chord)
                .map(|(points, vertices)| PreviewLoop::unmapped(points, vertices, LoopEnd::Closed))
        })
        .collect::<Result<Vec<_>, usize>>();
    Some(
        loops
            .map(|loops| CommittedOutline {
                node,
                plane,
                loops,
                kind: OutlineDrawing::Whole(ReadAs::Loops),
                frame: crate::display::FrameKey::drawn(doc.node_space(node), node),
                copy: None,
            })
            .map_err(|_| ()),
    )
}

/// **A failed profile's stand-in mark** ([`OutlineDrawing::StandIn`]):
/// the drawing is the loops the profile wrote, as far as they got
/// ([`WrittenLoops`]), and `lit` is the place its refusal names on them
/// ([`WrittenLoops::named`]).
#[derive(Clone, Debug, Default)]
pub struct StandIn {
    /// The failing place, as polylines in the frame of the drawing's
    /// [`PreviewLoop::points`]: each segment the refusal names, each
    /// whole loop it names, and where a loop refused by its replay or
    /// its resolve stops, a point ([`PreviewLoop::cut_tip`] of what it
    /// drew, or its anchor where it drew none: [`StandIn::points`]).
    /// Empty where the refusal names no place the loops draw.
    pub lit: Vec<Vec<[f64; 2]>>,
    /// Every arc and ellipse arc of the loops drawn, on the same frame: what bounds the
    /// drawing's reach from above beside its points
    /// (`crate::display`'s free-move box).
    pub arcs: Vec<Curved>,
}

impl StandIn {
    /// **The lit places that are a point** — a loop refused before any
    /// leg, or one that did not resolve, lit where it is — on the frame
    /// of the drawing's [`PreviewLoop::points`]. Part of what the stand-in
    /// draws: every reader of its drawing (the pick, the fit, the
    /// free-move box) reads these beside its loops, since a stand-in may
    /// be nothing else.
    pub fn points(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        (self.lit.iter()).filter_map(|lit| match lit[..] {
            [point] => Some(point),
            _ => None,
        })
    }

    /// **Where the failure's callout stands**: the point halfway along
    /// the first lit polyline by length (its one point, where it is
    /// one), on `plane`; `None` where nothing is lit.
    #[must_use]
    pub fn site_on(&self, plane: &SketchPlane<f64>) -> Option<Point3<f64>> {
        let first = self.lit.first()?;
        let leg = |pair: &[[f64; 2]]| libm::hypot(pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]);
        let half = first.windows(2).map(leg).sum::<f64>() / 2.0;
        let mut run = 0.0;
        let mut at = *first.first()?;
        for pair in first.windows(2) {
            let length = leg(pair);
            if run + length >= half && length > 0.0 {
                let t = (half - run) / length;
                at = [
                    pair[0][0] + t * (pair[1][0] - pair[0][0]),
                    pair[0][1] + t * (pair[1][1] - pair[0][1]),
                ];
                break;
            }
            run += length;
        }
        Some(plane.to_world(Point2::from_array(at)))
    }
}

/// **A failed profile or path drawn as far as it was written**, as
/// `kind` (README, the
/// stand-in paragraph): on the frame they were written on, each whole
/// loop closed, each loop its replay refused as the prefix before the
/// refused step, and the place the refusal names lit ([`StandIn`]).
/// `None` where no loop draws and nothing is lit; `Err` for loops that
/// cannot be flattened, or a frame that does not compose.
fn stand_in_drawing(
    (doc, node): (&Doc<ProfileProgram>, RecipeNodeId),
    written: &WrittenLoops,
    kind: fn(StandIn) -> OutlineDrawing,
    chord: f64,
) -> Option<Result<CommittedOutline, ()>> {
    let (loops, mark) = match stand_in_loops(written, chord) {
        Ok(drawn) => drawn,
        Err(()) => return Some(Err(())),
    };
    if loops.iter().all(|lp| lp.points.is_empty()) && mark.lit.is_empty() {
        return None;
    }
    let loops = (loops.into_iter())
        .filter(|lp| !lp.points.is_empty())
        .collect();
    let Ok(plane) = written_plane(written) else {
        return Some(Err(()));
    };
    let drawn = CommittedOutline {
        node,
        plane,
        loops,
        kind: kind(mark),
        frame: crate::display::FrameKey::drawn(doc.node_space(node), node),
        copy: None,
    };
    Some(Ok(drawn))
}

/// The loops a failed profile wrote, flattened at `chord`, one per
/// loop of [`WrittenLoops::loops`] (empty where nothing of it draws), and
/// its mark: the place its refusal names on them, and their arcs.
fn stand_in_loops(written: &WrittenLoops, chord: f64) -> Result<(Vec<PreviewLoop>, StandIn), ()> {
    let mut loops = Vec::with_capacity(written.loops.len());
    let mut arcs = Vec::new();
    // Where each loop that drew no leg is, by its index.
    let mut anchors = Vec::with_capacity(written.loops.len());
    for lp in &written.loops {
        let (vertices, segments, end, anchor) = match lp {
            WrittenLoop::Closed(lp) => (
                lp.vertices().to_vec(),
                leaving_arcs(lp),
                LoopEnd::Closed,
                None,
            ),
            WrittenLoop::Cut {
                drawn: Some(prefix),
                anchor,
            }
            | WrittenLoop::Unresolved {
                drawn: Some(prefix),
                anchor,
            } => (
                prefix.drawn.vertices(),
                prefix.drawn.arcs(),
                if prefix.drawn.closes() {
                    LoopEnd::Closed
                } else {
                    LoopEnd::Unfinished(None)
                },
                *anchor,
            ),
            WrittenLoop::Cut {
                drawn: None,
                anchor,
            }
            | WrittenLoop::Unresolved {
                drawn: None,
                anchor,
            } => (Vec::new(), Vec::new(), LoopEnd::Unfinished(None), *anchor),
        };
        arcs.extend(segments.iter().flatten());
        let (points, vertices) = flatten(&vertices, segments, chord).map_err(|_| ())?;
        anchors.push(anchor.filter(|_| points.is_empty()));
        loops.push(PreviewLoop::unmapped(points, vertices, end));
    }
    let lit = lit_place(&loops, &anchors, &written.named);
    Ok((loops, StandIn { lit, arcs }))
}

/// **The places a refusal names, on the loops a failed profile wrote**
/// ([`StandIn::lit`]): `loops` indexed as the refusal counts them, and
/// `anchors` where each that drew nothing is.
fn lit_place(
    loops: &[PreviewLoop],
    anchors: &[Option<Point2<f64>>],
    named: &[WrittenPlace],
) -> Vec<Vec<[f64; 2]>> {
    // Segment `at` of loop `lp`: its points from its vertex to the
    // next, the closing segment back to the first point.
    let segment = |lp: &PreviewLoop, at: usize| -> Option<Vec<[f64; 2]>> {
        let start = *lp.vertices.get(at)?;
        let mut out = match lp.vertices.get(at + 1) {
            Some(&end) => lp.points.get(start..=end)?.to_vec(),
            None => lp.points.get(start..)?.to_vec(),
        };
        if at + 1 == lp.vertices.len() && lp.end.closes() {
            out.extend(lp.points.first());
        }
        Some(out)
    };
    let mut lit: Vec<Vec<[f64; 2]>> = (named.iter())
        .filter_map(|place| match *place {
            WrittenPlace::Segment(at) => segment(loops.get(at.loop_index)?, at.segment_index),
            WrittenPlace::Loop(at) => {
                let lp = loops.get(at)?;
                let mut out = lp.points.clone();
                if lp.end.closes() {
                    out.extend(lp.points.first());
                }
                Some(out)
            }
            // Where a refused loop stops, as its edit preview marks it
            // ([`PreviewLoop::cut_tip`]): the tip of what it drew, else
            // the place it is.
            WrittenPlace::Stop(at) => {
                let lp = loops.get(at)?;
                (lp.cut_tip(lp.end.closes()).map(|tip| lp.points[tip]))
                    .or_else(|| anchors.get(at).copied().flatten().map(|p| p.to_array()))
                    .map(|tip| vec![tip])
            }
        })
        .collect();
    lit.retain(|polyline| !polyline.is_empty());
    lit
}

/// **A lattice tip state in words.**
///
/// [`TipState`]'s own `Debug` is the variant name — `PlainPoint`,
/// `RadiusArrivalDir` — which is the right thing in a backtrace and
/// the wrong thing in a tooltip: it names the state without saying
/// what about the chain put it there. One home for the phrasing,
/// because every place a reader meets a tip state (this module's
/// refusal sentences and the form's greyed-out choices) has to call
/// the same state the same thing.
pub fn tip_state_words(state: TipState) -> &'static str {
    match state {
        TipState::Entry => "as the first step",
        TipState::Open => "after a fillet, whose next side has no point or heading yet",
        TipState::Angle => "after a heading, with no point yet",
        TipState::PlainPoint => "at a point no side arrives at",
        TipState::DirectedPoint => "at the end of a side",
        TipState::DirectedPlain => "at a point no side arrives at, with a heading given",
        TipState::DirectedIncoming => "at the end of a side, with the next heading given",
        TipState::RadiusArrival => {
            "after a fillet onto an arc of a given radius, with no point or heading yet"
        }
        TipState::RadiusArrivalAt => {
            "after a fillet onto an arc of a given radius, with its point and no heading yet"
        }
        TipState::RadiusArrivalDir => {
            "after a fillet onto an arc of a given radius, with its heading and no point yet"
        }
        TipState::ViaArrival => "after a fillet onto an arc through points, with no heading yet",
        TipState::ViaArrivalStart => {
            "after a fillet onto an arc that ends at the start, with no heading yet"
        }
        TipState::Closed => "after the step that ends on the start",
    }
}

/// **The sentence for a choice the tip refuses**: `choice` cannot be
/// written where the chain stands, in the author's words. Every picker
/// that greys a refused choice says it through this, so a choice cannot
/// be greyed in two phrasings; a step already written is refused as
/// evaluation refuses it ([`Order`]).
pub fn not_here(choice: impl core::fmt::Display, state: TipState) -> String {
    format!(
        "\"{choice}\" cannot be written here, {}",
        tip_state_words(state)
    )
}

#[cfg(test)]
thread_local! {
    /// Replays run on this thread by [`replayable_prefix`] and
    /// [`open_prefix`], read by the perf test.
    pub(crate) static PREFIX_REPLAYS: core::cell::Cell<usize> =
        const { core::cell::Cell::new(0) };
    /// calls of [`tip_state_at`] on this thread.
    pub(crate) static TIP_REPLAYS: core::cell::Cell<usize> =
        const { core::cell::Cell::new(0) };
}

/// One replay the move check runs, counted for the perf test.
fn counted<R>(replay: impl FnOnce() -> R) -> R {
    #[cfg(test)]
    PREFIX_REPLAYS.with(|count| count.set(count.get() + 1));
    replay()
}

/// **How many of `steps` an open replay decides** —
/// [`replayable_prefix`] for steps that are not the whole path: the
/// rows before one shown as written, which the path goes on past. No
/// close is asked of them: a step is counted
/// when the replay takes it, and a path that only stops short of a leg
/// end is not refused for that (the one unfinished test,
/// [`PreviewError::is_unfinished`]).
///
/// **Never less than what the whole path through these steps builds.**
/// A refusal raised before the last step is the whole path's too; a
/// step pending on the rows after them (a fillet whose arrival they
/// end) and a geometric refusal the last step raises (which the next
/// step can settle: a cusp's leg) are counted taken. So what the rows
/// after them decide, it cannot see.
#[must_use]
pub fn open_prefix(steps: &[Step<f64>], tol: Tol) -> usize {
    match counted(|| replay_open(steps, tol)) {
        Ok(_) => steps.len(),
        Err(error) if replay_refusal(0, &error).is_unfinished() => steps.len(),
        // A geometric refusal the last step raises may be the open end's
        // own: the step after it can settle it (a cusp's leg, which the
        // next leg takes off the one it doubled back over). Undecided
        // here, so counted taken.
        Err(error)
            if matches!(error.kind, ReplayErrorKind::Path(_))
                && error.raised_at() + 1 >= steps.len() =>
        {
            steps.len()
        }
        Err(error) => error.step().min(steps.len()),
    }
}

/// **How many of `steps` replay before one is refused** — the
/// replayable prefix: all of them for a loop that closes, or a chain
/// the author has not finished (it is not refused for that), else the
/// place of the step the replay refuses. A geometric refusal counts as
/// a step order the lattice refuses does.
#[must_use]
pub fn replayable_prefix(steps: &[Step<f64>], tol: Tol) -> usize {
    match counted(|| replay_recording(steps, tol)) {
        Ok(_) => steps.len(),
        Err(refused) => refused.step().min(steps.len()),
    }
}

/// **A verb on hover**: what it does ([`Verb::meaning_as`]), then which
/// tips it follows ([`verb_follows`]) — one line each, the same two
/// lines wherever a verb is offered.
pub fn verb_hover(verb: Verb, read: ReadAs) -> String {
    format!("{}\n{}", verb.meaning_as(read), verb_follows(verb))
}

/// **A verb the tip refuses, on hover**: the refusal
/// ([`not_here`]), then the verb's own two lines
/// ([`verb_hover`]), so a greyed-out choice still says what it is
/// and what would take it.
pub fn refused_verb_hover(verb: Verb, state: TipState, read: ReadAs) -> String {
    format!(
        "{}\n{}",
        not_here(verb.phrase(), state),
        verb_hover(verb, read)
    )
}

/// **The tip states `verb` follows, as one sentence**: every state the
/// transition table gives it a row at ([`Verb::states`]), in the
/// table's order, each said as [`tip_state_words`] says it — so the
/// line lists exactly what the lattice admits, in the words a refusal
/// of the same verb uses. A state appears once: two rows at one state
/// would be two driver arms for one pair, the second unreachable.
pub fn verb_follows(verb: Verb) -> String {
    let states = verb.states();
    let mut line = String::from("Can be written ");
    let last = states.len().saturating_sub(1);
    for (i, &state) in states.iter().enumerate() {
        line.push_str(match i {
            0 => "",
            _ if i == last => "; or ",
            _ => "; ",
        });
        line.push_str(tip_state_words(state));
    }
    line.push('.');
    line
}

/// **The lattice state the chain is in just before `steps[at]`** —
/// asked of the replay the commit door runs, over the prefix alone.
///
/// `None` when the prefix does not say: a field that is not a number
/// (the preview beside the form reports it), or a prefix already
/// refused before `at` — that refusal is the prefix's own and the form
/// is already showing it. A prefix that closes answers
/// [`TipState::Closed`].
pub fn tip_state_at(steps: &[Step<f64>], at: usize, tol: Tol) -> Option<TipState> {
    #[cfg(test)]
    TIP_REPLAYS.with(|count| count.set(count.get() + 1));
    let prefix = &steps[..at];
    // Each step is lifted ALONE, so what is asked is only whether its
    // literals are numbers — a complete-loop verb inside a chain is
    // the lattice's to refuse, and a whole-chain lift would refuse it
    // first.
    if prefix
        .iter()
        .any(|step| LoopProgram::from_recorded(core::slice::from_ref(step)).is_err())
    {
        return None;
    }
    match replay(prefix, tol) {
        Ok(_) => Some(TipState::Closed),
        Err(e) => match e.kind {
            ReplayErrorKind::Transition { state, verb: None } if e.raised_at() == at => Some(state),
            _ => None,
        },
    }
}

/// **Does the lattice have a row for `verb` at `state`?** — read off
/// the transition table ([`Verb::states`]), not probed. `None` (the
/// state is not known, [`tip_state_at`]) admits every verb: the form
/// cannot say more than the chain does, and the preview reports
/// whatever the replay refuses.
///
/// # Errors
///
/// The tip's state, when the table has no row for `verb` there — the
/// sentence a form greys a choice out with.
pub fn admits_at(state: Option<TipState>, verb: Verb) -> Result<(), TipState> {
    match state {
        Some(state) if !verb.states().contains(&state) => Err(state),
        _ => Ok(()),
    }
}

/// **A step of `verb` whose arc specs are ones the lattice takes at
/// `state`**: [`fresh_step`], with each arc spec replaced by the first
/// form its dispatcher admits there ([`arc_specs_at`]). A verb picked
/// from the combo is well-typed the moment it lands, rather than
/// starting in a mode its row refuses and waiting to be switched.
pub fn fresh_step_at(verb: Verb, state: Option<TipState>) -> Step<f64> {
    let mut step = fresh_step(verb);
    let Some(state) = state else {
        return step;
    };
    let forms = arc_specs_at(verb, state);
    let fresh = |at: usize, spec: &mut ArcData<f64>| {
        if let Some(fresh) = forms.get(at).and_then(|forms| fresh_spec(forms)) {
            *spec = fresh;
        }
    };
    match &mut step {
        Step::ArcTo(spec) | Step::FilletArc { spec, .. } | Step::ArcFillet { spec, .. } => {
            fresh(0, spec);
        }
        Step::ArcFilletArc { spec, spec2, .. } => {
            fresh(0, spec);
            fresh(1, spec2);
        }
        // A tip that heads nowhere has no ray to round off: its fillet
        // leaves along an arc.
        Step::FilletOne(fillet) => {
            let heads = matches!(state, TipState::DirectedPlain | TipState::DirectedIncoming);
            if let Some(from) = (forms.first().filter(|_| !heads)).and_then(|f| fresh_spec(f)) {
                *fillet = Rounding::between(
                    FilletFrom::Arc(from),
                    fillet.radius(),
                    ArcSide::Left,
                    fillet.to(),
                );
            }
        }
        // No arc spec to freshen.
        Step::Start(_)
        | Step::At(_)
        | Step::Angle(_)
        | Step::Toward { .. }
        | Step::Tangent
        | Step::Cusp
        | Step::Turn(_)
        | Step::Line(_)
        | Step::LineToCoordinate { .. }
        | Step::LineTo(_)
        | Step::EllipseTo { .. }
        | Step::ArcOnto(_)
        | Step::Fillet { .. }
        | Step::FarEndTo(_)
        | Step::CloseTo
        | Step::Circle { .. }
        | Step::CircleSplit { .. }
        | Step::Ellipse { .. }
        | Step::Rectangle { .. } => {}
    }
    step
}

/// **Where in its step a leg stands**: it opens the step, a corner after
/// it, or it ends the step, and the next row starts where it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LegPlace {
    Opens,
    Ends,
}

/// **The legs a step of `shape` draws to an end or about a centre**, in its
/// own order: where each stands, and whether it is written at the
/// arrival's roles, as a fillet's arrival is.
fn leg_places(shape: StepShape) -> &'static [(LegPlace, bool)] {
    if let StepShape::FilletOne(FromForm::Arc(_), _) = shape {
        return &[(LegPlace::Opens, false), (LegPlace::Ends, true)];
    }
    match shape.verb() {
        Verb::LineTo | Verb::LineToCoordinate | Verb::ArcTo | Verb::EllipseTo | Verb::ArcOnto => {
            &[(LegPlace::Ends, false)]
        }
        Verb::FilletArc | Verb::FilletOne => &[(LegPlace::Ends, true)],
        Verb::ArcFillet => &[(LegPlace::Opens, false)],
        Verb::ArcFilletArc => &[(LegPlace::Opens, false), (LegPlace::Ends, true)],
        Verb::Start
        | Verb::At
        | Verb::Angle
        | Verb::Toward
        | Verb::Tangent
        | Verb::Cusp
        | Verb::Turn
        | Verb::Line
        | Verb::Fillet
        | Verb::FarEndTo
        | Verb::CloseTo
        | Verb::Circle
        | Verb::CircleSplit
        | Verb::Ellipse
        | Verb::Rectangle => &[],
    }
}

/// **Which leg of a step of `was` a step of `now` has as its `nth`**: the
/// one that stands in the same place, or the one leg of each.
///
/// So the end that is kept is where the step ended, since the next row
/// starts there: `arc, fillet corner, arc` made a verb of one leg that
/// ends the step keeps its second arc, and made `arc, fillet corner`, whose
/// leg opens the step, keeps its first; and a verb of one leg that ends
/// the step, made `arc, fillet corner, arc`, is its second arc.
fn shared_leg(was: StepShape, now: StepShape, nth: usize) -> Option<usize> {
    let (from, to) = (leg_places(was), leg_places(now));
    let &(place, _) = to.get(nth)?;
    (from.iter().position(|&(each, _)| each == place))
        .or_else(|| (from.len() == 1 && to.len() == 1).then_some(0))
}

/// **Whether an argument of a leg is written at the arrival's roles**
/// ([`leg_places`]), and the role that is the same argument's at the
/// other; `None` for an argument that no leg has at both.
fn leg_role(arg: StepArg) -> Option<(bool, StepArg)> {
    Some(match arg {
        StepArg::TargetX => (false, StepArg::Target2X),
        StepArg::TargetY => (false, StepArg::Target2Y),
        StepArg::ViaX => (false, StepArg::Via2X),
        StepArg::ViaY => (false, StepArg::Via2Y),
        StepArg::CenterX => (false, StepArg::Center2X),
        StepArg::CenterY => (false, StepArg::Center2Y),
        StepArg::CarrierRadius => (false, StepArg::CarrierRadius2),
        StepArg::SweepVal => (false, StepArg::SweepVal2),
        StepArg::ArcLenVal => (false, StepArg::ArcLenVal2),
        StepArg::Bulge => (false, StepArg::Bulge2),
        StepArg::Target2X => (true, StepArg::TargetX),
        StepArg::Target2Y => (true, StepArg::TargetY),
        StepArg::Via2X => (true, StepArg::ViaX),
        StepArg::Via2Y => (true, StepArg::ViaY),
        StepArg::Center2X => (true, StepArg::CenterX),
        StepArg::Center2Y => (true, StepArg::CenterY),
        StepArg::CarrierRadius2 => (true, StepArg::CarrierRadius),
        StepArg::SweepVal2 => (true, StepArg::SweepVal),
        StepArg::ArcLenVal2 => (true, StepArg::ArcLenVal),
        StepArg::Bulge2 => (true, StepArg::Bulge),
        _ => return None,
    })
}

/// **The role at which a step of `was` writes the argument that a step of
/// `now` writes at `arg`**: its own, or, of a leg ([`shared_leg`]), the
/// same argument of the leg that is kept.
///
/// `None` where `was` has no such leg, and between a whole loop and a
/// path's step: a circle's radius is not a corner's, nor its centre an
/// arc's. The direction an `arc onto` or a fillet's side arrives along is
/// no other step's: a heading is how a leg leaves, and an ellipse's is how
/// it stretches.
fn shared_role(was: StepShape, now: StepShape, arg: StepArg) -> Option<StepArg> {
    if was.verb().is_loop_form() != now.verb().is_loop_form() {
        return None;
    }
    let directs = matches!(arg, StepArg::AngleVal | StepArg::DirX | StepArg::DirY);
    let arrives = |shape: StepShape| matches!(shape.verb(), Verb::ArcOnto | Verb::FilletOne);
    if directs && arrives(was) != arrives(now) {
        return None;
    }
    // No leg's.
    let Some((arrival, twin)) = leg_role(arg) else {
        return Some(arg);
    };
    // A whole loop's centre is of no leg either.
    let Some(nth) = (leg_places(now).iter()).position(|&(_, second)| second == arrival) else {
        return Some(arg);
    };
    let (_, second) = leg_places(was)[shared_leg(was, now, nth)?];
    Some(if second == arrival { arg } else { twin })
}

/// **What a step's leg is written as**: a target alone, one coordinate of
/// where its heading takes it, an arc spec, or an ellipse arc's way round
/// and target.
#[derive(Clone, Copy, Debug)]
enum Leg {
    To(Target<f64>),
    Until(CoordinateAxis, f64),
    Arc(ArcData<f64>),
    Ellipse(ArcSweep, Target<f64>),
}

impl Leg {
    /// The target it is written to; where a coordinate stops it,
    /// [`Site::until`] says.
    fn end(self) -> Option<Target<f64>> {
        match self {
            Self::Until(..) => None,
            Self::To(at) | Self::Ellipse(_, at) => Some(at),
            Self::Arc(spec) => spec.target().copied(),
        }
    }

    /// The kind of target that a leg to the same end has.
    fn end_kind(self) -> Option<TargetKind> {
        match self {
            Self::Until(..) => Some(TargetKind::Point),
            leg => leg.end().map(|end| end.kind()),
        }
    }

    /// Its arc's mode, and the form its end is written in: a target of a
    /// kind, or the coordinate of an axis.
    fn form(self) -> (Option<ArcMode>, Option<TargetKind>, Option<CoordinateAxis>) {
        match self {
            Self::To(end) | Self::Ellipse(_, end) => (None, Some(end.kind()), None),
            Self::Until(axis, _) => (None, None, Some(axis)),
            Self::Arc(spec) => (Some(spec.mode()), spec.target().map(|end| end.kind()), None),
        }
    }

    /// The way it turns, where its form writes that ([`Site::turns`] reads
    /// a through point too).
    fn turns(self) -> Option<ArcSide> {
        let left = match self {
            Self::To(_)
            | Self::Until(..)
            | Self::Arc(ArcData::Via { .. } | ArcData::End { .. }) => return None,
            Self::Arc(
                ArcData::Radius { side, .. }
                | ArcData::Sweep { side, .. }
                | ArcData::ArcLen { side, .. },
            ) => return Some(side),
            Self::Arc(ArcData::Bulge { b, .. }) => b >= 0.0,
            Self::Arc(ArcData::Center { winding, .. }) | Self::Ellipse(winding, _) => {
                winding == ArcSweep::Ccw
            }
        };
        Some(if left { ArcSide::Left } else { ArcSide::Right })
    }
}

/// The way round a centre that bends to `side`.
fn winding_to(side: ArcSide) -> ArcSweep {
    match side {
        ArcSide::Left => ArcSweep::Ccw,
        ArcSide::Right => ArcSweep::Cw,
    }
}

/// The legs a step draws to an end or about a centre, in its own order.
fn legs(step: &Step<f64>) -> [Option<Leg>; 2] {
    match *step {
        Step::LineTo(at) => [Some(Leg::To(at)), None],
        Step::ArcOnto(at) => [Some(Leg::To(end_of(&at))), None],
        Step::LineToCoordinate { axis, at } => [Some(Leg::Until(axis, at)), None],
        Step::EllipseTo {
            winding, target, ..
        } => [Some(Leg::Ellipse(winding, target)), None],
        Step::ArcTo(arc)
        | Step::FilletArc { spec: arc, .. }
        | Step::ArcFillet { spec: arc, .. } => [Some(Leg::Arc(arc)), None],
        Step::ArcFilletArc { spec, spec2, .. } => [Some(Leg::Arc(spec)), Some(Leg::Arc(spec2))],
        Step::FilletOne(fillet) => {
            let to = Some(match fillet.to() {
                FilletTo::Line(LineArrival::Along { p, .. }) => Leg::To(Target::Point(p)),
                FilletTo::Line(LineArrival::EndsAt(end)) => Leg::To(end_of(&end)),
                FilletTo::Arc(ArcArrival::Center { c, winding, target }) => {
                    Leg::Arc(ArcData::Center { c, winding, target })
                }
                FilletTo::Arc(ArcArrival::Radius { r, side, .. }) => {
                    Leg::Arc(ArcData::Radius { r, side })
                }
                FilletTo::Arc(ArcArrival::Via { q, end }) => Leg::Arc(ArcData::Via {
                    q,
                    target: end_of(&end),
                }),
            });
            match fillet.from() {
                FilletFrom::Ahead => [to, None],
                FilletFrom::Arc(from) => [Some(Leg::Arc(from)), to],
            }
        }
        Step::Start(_)
        | Step::At(_)
        | Step::Angle(_)
        | Step::Toward { .. }
        | Step::Tangent
        | Step::Cusp
        | Step::Turn(_)
        | Step::Line(_)
        | Step::FarEndTo(_)
        | Step::Fillet { .. }
        | Step::CloseTo
        | Step::Circle { .. }
        | Step::CircleSplit { .. }
        | Step::Ellipse { .. }
        | Step::Rectangle { .. } => [None, None],
    }
}

/// **The step that another takes the place of**, and which of its
/// arguments an expression drives. The document keeps those
/// ([`HeldStep::written`]), so they never give way.
#[derive(Clone, Copy, Debug)]
pub struct Was<'a> {
    /// It, at its arguments' values.
    pub step: &'a Step<f64>,
    /// The arguments that an expression drives.
    pub driven: &'a [StepArg],
}

impl<'a> Was<'a> {
    /// `step`, its every argument a number.
    #[must_use]
    pub fn plain(step: &'a Step<f64>) -> Self {
        Self { step, driven: &[] }
    }
}

/// **A kind of number that a step keeps of the one whose place it takes**
/// ([`Shared`]), the one that is missed least first: where the leg ends is
/// where the next row starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kept {
    /// What shapes a leg between its ends: a centre, a through point, a
    /// bulge, a radius.
    Shape,
    /// Any other number: a corner's radius, a loop's size, an ellipse arc's
    /// direction and stretch.
    Own,
    /// The way a leg turns.
    Turn,
    End,
}

impl Kept {
    fn of(arg: StepArg) -> Self {
        match (arg, leg_role(arg)) {
            (StepArg::TargetX | StepArg::TargetY | StepArg::Target2X | StepArg::Target2Y, _) => {
                Self::End
            }
            (_, Some(_)) => Self::Shape,
            (_, None) => Self::Own,
        }
    }
}

/// **The kinds of number that give way** ([`Kept`]), none by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GivesWay(u8);

impl GivesWay {
    fn with(self, kind: Kept) -> Self {
        Self(self.0 | 1 << kind as u8)
    }

    fn has(self, kind: Kept) -> bool {
        self.0 & 1 << kind as u8 != 0
    }

    /// Each set of the kinds in `self`, the fewest kinds first, and of as
    /// many the one whose most missed kind is missed least.
    fn sets(self) -> Vec<Self> {
        let mut sets: Vec<Self> = (0..=self.0)
            .filter(|set| set & !self.0 == 0)
            .map(Self)
            .collect();
        sets.sort_by_key(|set| (set.0.count_ones(), set.0));
        sets
    }
}

/// **What a placed leg's fresh numbers are placed around**: what it has of
/// the leg it takes the place of ([`Shared`]).
#[derive(Clone, Copy, Debug, Default)]
struct KeptLeg {
    end: Option<Target<f64>>,
    turns: Option<ArcSide>,
    /// Its arc's centre, where the leg starts at the pen.
    centre: Option<[f64; 2]>,
    /// The way the path turns at the fillet that the step is, which the
    /// step's first leg has for it.
    rounds: Option<ArcSide>,
}

/// **What the step that takes `was`'s place has of it**: the one home of
/// what two verbs, or two forms of one, share — the arguments
/// ([`shared_role`]), and each kept leg's end and the way it turns
/// ([`shared_leg`]). A number that both have is `was`'s, unless the step
/// builds only once it has given way ([`GivesWay`]).
///
/// **Nothing of an arc that both have gives way**, one of the same mode to
/// an end of the same form: it is the arc that the person drew. Off a
/// direction bound before it, it still does where it does not leave along
/// that.
struct Shared<'a> {
    was: Was<'a>,
    /// The step that takes its place, values erased.
    now: StepShape,
    /// Which of that verb's legs are arcs that both have.
    same: [bool; 2],
    written: Option<HeldStep>,
    tol: Tol,
}

impl<'a> Shared<'a> {
    /// What `shape`, a step at `site`, has of `was`.
    fn of(was: Was<'a>, shape: &Step<f64>, site: &Site, tol: Tol) -> Self {
        let now = shape_of_recorded(shape);
        let (had, has) = (Self::legs(was.step, now), legs(shape));
        let same = [0, 1].map(|nth| match (had[nth], has[nth]) {
            (Some(had @ Leg::Arc(_)), Some(has)) => {
                had.form() == has.form() && !site.determines(shape)
            }
            _ => false,
        });
        Self {
            was,
            now,
            same,
            written: HeldStep::fresh(*was.step, Notation::CANONICAL, &|_| None).ok(),
            tol,
        }
    }

    /// `was`'s legs, in the order in which a step of `now` has them.
    fn legs(was: &Step<f64>, now: StepShape) -> [Option<Leg>; 2] {
        let (has, was) = (legs(was), shape_of_recorded(was));
        [0, 1].map(|nth| has[shared_leg(was, now, nth)?])
    }

    /// Whether `arg` is an expression's in the step whose place is taken.
    fn driven(&self, arg: StepArg) -> bool {
        shared_role(shape_of_recorded(self.was.step), self.now, arg)
            .is_some_and(|arg| self.was.driven.contains(&arg))
    }

    /// Which leg of the step has `arg`.
    fn leg_of(&self, arg: StepArg) -> Option<usize> {
        let (arrival, _) = leg_role(arg)?;
        (leg_places(self.now).iter()).position(|&(_, second)| second == arrival)
    }

    /// Whether `kind`, of the `nth` leg or of none, is kept where `gone`
    /// gives way.
    fn keeps(&self, nth: Option<usize>, kind: Kept, gone: GivesWay) -> bool {
        nth.is_some_and(|nth| self.same[nth]) || !gone.has(kind)
    }

    /// The kinds of number that `step`, at `site`, has of `was` and that
    /// can give way.
    fn can_give(&self, step: &Step<f64>, site: &Site) -> GivesWay {
        let every = GivesWay::default()
            .with(Kept::Shape)
            .with(Kept::Own)
            .with(Kept::Turn)
            .with(Kept::End);
        let args = (step_args(step).into_iter())
            .filter(|&arg| {
                let was = self.was.step;
                !self.driven(arg)
                    && !self.keeps(self.leg_of(arg), Kept::of(arg), every)
                    && shared_role(shape_of_recorded(was), self.now, arg)
                        .is_some_and(|arg| step_args(was).contains(&arg))
            })
            .map(Kept::of);
        // An end at the start is no argument of the step's, nor is where a
        // coordinate stopped a leg.
        let had = Self::legs(self.was.step, self.now);
        let bare = |nth: usize, end: &Target<f64>| {
            !matches!(end, Target::Point(_)) || matches!(had[nth], Some(Leg::Until(..)))
        };
        let legs = self.kept(site, GivesWay::default()).into_iter().enumerate();
        let of_legs = legs
            .filter(|&(nth, _)| !self.same[nth])
            .flat_map(|(nth, leg)| {
                let end = leg.end.filter(|end| bare(nth, end));
                let turns = leg.turns.or(leg.rounds);
                [turns.map(|_| Kept::Turn), end.map(|_| Kept::End)]
            })
            .flatten();
        args.chain(of_legs)
            .fold(GivesWay::default(), GivesWay::with)
    }

    /// What the step's legs at `site` have of `was`'s, where `gone` gives
    /// way.
    fn kept(&self, site: &Site, gone: GivesWay) -> [KeptLeg; 2] {
        let legs = Self::legs(self.was.step, self.now);
        [0, 1].map(|nth| {
            let Some(leg) = legs[nth] else {
                return KeptLeg::default();
            };
            let keeps = |what| self.keeps(Some(nth), what, gone);
            // An arrival's leg starts at its corner, and not at the pen.
            let at_pen = |shape, nth| matches!(leg_places(shape).get(nth), Some((_, false)));
            let was = shape_of_recorded(self.was.step);
            let from_pen = shared_leg(was, self.now, nth).is_some_and(|nth| at_pen(was, nth));
            let turns = if from_pen {
                site.turns(leg)
            } else {
                leg.turns()
            };
            let centre = match leg {
                Leg::Arc(ArcData::Center { c, .. }) if from_pen && at_pen(self.now, nth) => {
                    Some([c.x, c.y])
                }
                _ => None,
            };
            let end = match leg {
                Leg::Until(axis, at) => site.until(axis, at).map(Target::Point),
                leg => leg.end(),
            };
            KeptLeg {
                end: end.filter(|_| keeps(Kept::End)),
                turns: turns.filter(|_| keeps(Kept::Turn)),
                centre: centre.filter(|_| keeps(Kept::Shape)),
                rounds: match self.was.step {
                    Step::FilletOne(fillet) => fillet.turns().filter(|_| keeps(Kept::Turn)),
                    _ => None,
                },
            }
        })
    }

    /// `step`, placed around what its legs keep ([`KeptLeg`]), with every
    /// argument that it shares with `was` as it is there, where `gone`
    /// gives way.
    fn onto(&self, step: Step<f64>, gone: GivesWay) -> Step<f64> {
        let keeps = |arg| self.driven(arg) || self.keeps(self.leg_of(arg), Kept::of(arg), gone);
        (self.written.as_ref())
            .and_then(|written| {
                let step = HeldStep::fresh(step, Notation::CANONICAL, &|_| None).ok()?;
                written
                    .shared_with(&step, keeps)
                    .step(&|_| None, self.tol)
                    .ok()
            })
            .unwrap_or(step)
    }
}

/// **[`fresh_step_at`]'s step in `was`'s forms**, where `state` takes
/// them: a target of the form `was`'s leg has, and an arc of `was`'s mode,
/// else of a mode that ends on a target of that form.
fn fresh_step_from(verb: Verb, state: Option<TipState>, was: &Step<f64>) -> Step<f64> {
    let mut step = fresh_step_at(verb, state);
    let shared = Shared::legs(was, shape_of_recorded(&step));
    let forms = state.map_or(&[][..], |state| arc_specs_at(verb, state));
    let to = |at: &mut Target<f64>| {
        if let Some(kind) = shared[0].and_then(Leg::end_kind) {
            *at = fresh_target(kind);
        }
    };
    let arc = |nth: usize, spec: &mut ArcData<f64>| {
        let (Some(leg), Some(forms)) = (shared[nth], forms.get(nth)) else {
            return;
        };
        let end = leg.end_kind();
        let mode = match leg {
            Leg::Arc(was) => was.mode(),
            Leg::To(_) | Leg::Until(..) | Leg::Ellipse(..) => spec.mode(),
        };
        let taken = (forms.admits(mode, end).then_some((mode, end)))
            .or_else(|| forms.forms().iter().copied().find(|&(_, at)| at == end));
        if let Some((mode, end)) = taken {
            *spec = fresh_arc(mode);
            if let (Some(at), Some(kind)) = (spec.target_mut(), end) {
                *at = fresh_target(kind);
            }
        }
    };
    match &mut step {
        Step::LineTo(at) | Step::EllipseTo { target: at, .. } => to(at),
        Step::ArcOnto(at) => {
            let mut end = end_of(at);
            to(&mut end);
            *at = re_ended(at, end);
        }
        Step::ArcTo(spec) | Step::FilletArc { spec, .. } | Step::ArcFillet { spec, .. } => {
            arc(0, spec);
        }
        Step::ArcFilletArc { spec, spec2, .. } => {
            arc(0, spec);
            arc(1, spec2);
        }
        Step::FilletOne(fillet) => {
            let (from, to) = (fillet.from(), fillet.to());
            let (nth, from) = match from {
                FilletFrom::Ahead => (0, from),
                FilletFrom::Arc(mut from) => {
                    arc(0, &mut from);
                    (1, FilletFrom::Arc(from))
                }
            };
            let end = shared[nth]
                .and_then(Leg::end_kind)
                .map_or(Target::Point(Point2::new(0.01, 0.01)), fresh_target);
            // An arc about a centre or through a point is one that a side
            // can arrive on.
            let to = match shared[nth] {
                Some(Leg::Arc(ArcData::Center { .. })) => {
                    fresh_fillet_to(ToForm::Center(ArcSweep::Ccw, end.kind()))
                }
                Some(Leg::Arc(ArcData::Via { .. })) => fresh_fillet_to(ToForm::Via(end.kind())),
                _ => match to {
                    FilletTo::Line(LineArrival::EndsAt(at)) => {
                        FilletTo::Line(LineArrival::EndsAt(re_ended(&at, end)))
                    }
                    to => to,
                },
            };
            *fillet = Rounding::between(from, fillet.radius(), ArcSide::Left, to);
        }
        // No leg to a target.
        Step::Start(_)
        | Step::At(_)
        | Step::Angle(_)
        | Step::Toward { .. }
        | Step::Tangent
        | Step::Cusp
        | Step::Turn(_)
        | Step::Line(_)
        | Step::LineToCoordinate { .. }
        | Step::Fillet { .. }
        | Step::FarEndTo(_)
        | Step::CloseTo
        | Step::Circle { .. }
        | Step::CircleSplit { .. }
        | Step::Ellipse { .. }
        | Step::Rectangle { .. } => {}
    }
    step
}

/// **The size a step is placed at where nothing is drawn**: a round
/// centimetre, a fifth of the frame an empty viewport shows.
pub const NOTHING_DRAWN: f64 = 0.01;

/// **The radius a path bends at until its author says another**: twice
/// the leg a path starts with, a bend that is seen beside its legs.
pub const PATH_BEND: f64 = 2.0 * NOTHING_DRAWN;

/// **The share of what is already there a created value is sized at**:
/// an extrude's depth of its profile's longer side, a blend's size of
/// the body's shortest edge, a step's corner of the legs beside it — a
/// quarter, small enough to sit inside what it is measured on, large
/// enough to see.
pub const SCALED_SHARE: f64 = 0.25;

/// **A profile's extent**, `[min, max]` in metres in its own
/// coordinates: each loop's vertices and each arc's whole circle or
/// ellipse, so the bound is never narrower than the profile. `None` for
/// one with no loops.
pub(crate) fn extent(profile: &pncad::profile::ValidatedProfile<f64>) -> Option<[[f64; 2]; 2]> {
    span(profile.loops().flat_map(|lp| {
        let vertices = lp.vertices().iter().map(|p| [[p.x, p.y], [p.x, p.y]]);
        let arcs = (lp.segments().iter()).filter_map(|s| carrier_extent(s.kind));
        vertices.chain(arcs).collect::<Vec<_>>()
    }))
}

/// The box of a segment's whole circle or ellipse, `[min, max]` in
/// metres; `None` for a line, whose carrier has none.
pub(crate) fn carrier_extent(kind: pncad::profile::SegmentKind<f64>) -> Option<[[f64; 2]; 2]> {
    let (c, x, y) = match kind {
        pncad::profile::SegmentKind::Line { .. } => return None,
        pncad::profile::SegmentKind::Arc { arc, .. } => (arc.centre, arc.radius, arc.radius),
        pncad::profile::SegmentKind::Ellipse { ellipse: e, .. } => {
            let u = e.principal.get();
            (
                e.centre,
                libm::hypot(e.semi_u * u.x, e.semi_v * u.y),
                libm::hypot(e.semi_u * u.y, e.semi_v * u.x),
            )
        }
    };
    Some([[c.x - x, c.y - y], [c.x + x, c.y + y]])
}

/// **The box `boxes` span together**, `[min, max]`; `None` for none.
pub fn span(boxes: impl IntoIterator<Item = [[f64; 2]; 2]>) -> Option<[[f64; 2]; 2]> {
    boxes.into_iter().reduce(|[lo, hi], [a, b]| {
        [
            [lo[0].min(a[0]), lo[1].min(a[1])],
            [hi[0].max(b[0]), hi[1].max(b[1])],
        ]
    })
}

/// **A box's longer side**, where it is a positive, finite length.
pub fn longer_side([lo, hi]: [[f64; 2]; 2]) -> Option<f64> {
    Some((hi[0] - lo[0]).max(hi[1] - lo[1])).filter(|side| side.is_finite() && *side > 0.0)
}

/// **A step of `verb` placed where its row stands**, between the steps
/// `before` and `after` it in its loop: [`fresh_step_at`]'s step, its
/// numbers set by what is drawn around it ([`placed`]). A step that takes
/// the place of `was`, whose verb the person changed, keeps each number
/// that both verbs have as it was written.
#[must_use]
pub fn placed_step(
    (verb, state, read): (Verb, Option<TipState>, ReadAs),
    was: Option<Was<'_>>,
    around: (&[Step<f64>], &[Step<f64>]),
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> Step<f64> {
    let shape = was.map_or_else(
        || fresh_step_at(verb, state),
        |was| fresh_step_from(verb, state, was.step),
    );
    placed((shape, read), was, around, within, notation, tol)
}

/// **`shape` with its numbers placed where its row stands**, between
/// the steps `before` and `after` it in its loop — its verb, arc modes
/// and target forms kept, every number set by what is drawn around it
/// rather than a fixed number that may double back. A number that `was`,
/// the step it takes the place of, has too ([`Shared`]) stays as it
/// is there, and the others are placed around it. **It gives way only
/// where the step itself, after what is before it, does not build with it
/// at any placing tried**, and as few kinds of number as let it build
/// ([`GivesWay`]). What the step makes of the rest of the loop moves none.
/// The others are placed so:
///
/// - A point it runs to: off the middle of the leg it splits, bent out
///   of the loop by a quarter of that leg, where a step follows it; at
///   the open end of a chain, a quarter turn left off the leg it ends
///   and as long (along `+x` off a lone `start`), so legs picked one after
///   another draw a square — the last of them closing on the start,
///   [`Target::Start`], where it lands there. A `line_to`
///   after a direction runs on along the heading, the one ray it may
///   land on.
/// - A chain's `start`, and a complete loop: on the origin, or the
///   middle of `within` (the profile's drawn extent).
/// - A length, a radius, a corner: the leg it sits on, or the loop's or
///   the profile's size, by [`SCALED_SHARE`] where it has to fit beside
///   the legs.
/// - A direction (`angle`, `toward`, `turn`): along the leg the row
///   splits, so the step after it still runs along it; off an open
///   end, the way a placed leg would aim. An arc of any mode: turned
///   left, an `arc_onto` by a quarter turn. An `arc_onto` off a direction
///   bound before it, or an `arc_to` there in a mode that fixes its own departure: the one arc that leaves along that
///   direction to its end ([`Site::determines`]).
///
/// Each placing is previewed, and of those with which the step builds, the
/// first with which the whole loop draws is the one written, else the first
/// that adds no refusal to the loop, else the first. They are tried in
/// this order: as above, bent the other way (into a concave notch's mouth
/// rather than across it), aimed ahead or right, then smaller, by a half
/// and a tenth. **Its numbers are round in
/// `notation`** ([`Site::grids`]), each placing tried on finer grids
/// before the next is, and last at the numbers the geometry gives: an
/// arc whose centre must stand level between its ends may stand on no
/// grid. Some steps no placing makes
/// valid where they are put, and they are written at the first placing
/// (with which they build, if any), with their row showing the refusal
/// like any other written step's:
/// a step that leaves the tip where the step after it has no row (a
/// fillet's open arrival before a leg — the verb is refused, not a
/// number); a joint declared where the joint is not one (`tangent` or
/// `cusp` at a square corner); and the compound fillets (`fillet_arc`,
/// `arc_fillet_arc`), whose arcs are placed at one mode's numbers and
/// whose fillet the corner beside them may leave no room for; and an
/// `ellipse_to` before a turn, whose next line may run back through it.
/// Where nothing is drawn at all, sizes are [`NOTHING_DRAWN`].
///
/// **A path's leg that goes on along its heading is placed by lengths and
/// angles alone** ([`Site::path_step`]), so an edit of an earlier leg
/// carries it along.
#[must_use]
pub fn placed(
    (shape, read): (Step<f64>, ReadAs),
    was: Option<Was<'_>>,
    (before, after): (&[Step<f64>], &[Step<f64>]),
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> Step<f64> {
    let site = Site::of(before, after, within, tol);
    let grids = site.grids(notation);
    let chord = 0.01 * site.room;
    // Which coordinate a leg runs until is the person's where the step
    // before said one.
    let mut shape = shape;
    if let Step::LineToCoordinate { axis, .. } = &mut shape
        && !was.is_some_and(|was| matches!(was.step, Step::LineToCoordinate { .. }))
    {
        *axis = site.along();
    }
    let standing = |row: Option<Step<f64>>| {
        let steps: Vec<Step<f64>> = before
            .iter()
            .copied()
            .chain(row)
            .chain(after.iter().copied())
            .collect();
        Standing::of(&steps, tol, chord)
    };
    let builds = |step: Step<f64>| {
        let steps = [before, &[step]].concat();
        Standing::of(&steps, tol, chord) != Standing::Refused
    };
    let determined = site.determines(&shape);
    let shared = was.map(|was| Shared::of(was, &shape, &site, tol));
    // Every placing around what stays where `gone` gives way: a path's own
    // numbers first.
    let site = &site;
    let placings = |gone: GivesWay| {
        let shared = shared.as_ref();
        let kept = shared.map_or([KeptLeg::default(); 2], |shared| shared.kept(site, gone));
        let path = (grids.into_iter())
            .filter(move |_| read == ReadAs::Path)
            .filter_map(move |grid| site.path_step(shape, kept[0].turns, grid));
        let placed = Placing::all()
            .flat_map(move |placing| grids.map(|grid| (placing, grid)))
            .map(move |(placing, grid)| site.place(shape, kept, placing, grid));
        path.chain(placed)
            .map(move |step| shared.map_or(step, |shared| shared.onto(step, gone)))
            // The end of an arc off a bound direction says which way it
            // turns.
            .filter(move |step| {
                let turns = legs(step)[0].and_then(|leg| site.turns(leg));
                !determined || (kept[0].turns.zip(turns)).is_none_or(|(kept, now)| kept == now)
            })
    };
    let first = placings(GivesWay::default())
        .next()
        .unwrap_or_else(|| site.place(shape, [KeptLeg::default(); 2], Placing::FIRST, grids[0]));
    if Standing::of(before, tol, chord) == Standing::Refused {
        return first;
    }
    let without = standing(None);
    let gives =
        (shared.as_ref()).map_or(GivesWay::default(), |shared| shared.can_give(&first, site));
    let mut tried: Vec<Step<f64>> = Vec::new();
    for gone in gives.sets() {
        if tried.len() > MOST_PLACINGS && gone != gives {
            continue;
        }
        let mut best: Option<(bool, Step<f64>)> = None;
        for step in placings(gone) {
            if tried.iter().any(|each| same_step(each, &step)) {
                continue;
            }
            tried.push(step);
            if !builds(step) {
                continue;
            }
            let with = standing(Some(step));
            if with == Standing::Clean {
                return step;
            }
            let no_worse = with <= without;
            if best.is_none_or(|(best, _)| no_worse && !best) {
                best = Some((no_worse, step));
            }
        }
        if let Some((_, step)) = best {
            return step;
        }
    }
    first
}

/// How many placings are tried before the sets of what gives way
/// ([`GivesWay::sets`]) are skipped to the last, where all of it does.
const MOST_PLACINGS: usize = 300;

/// **`now` re-placed where its form moved from `was`'s** — a target
/// switched from the start to a point, an arc switched to another mode
/// — at [`placed`]'s numbers for what the new form has and the old did
/// not, every other number kept as it was written where the step builds
/// with it. `None` where no form moved.
#[must_use]
pub fn replaced(
    was: Was<'_>,
    (now, read): (&Step<f64>, ReadAs),
    around: (&[Step<f64>], &[Step<f64>]),
    within: Option<[[f64; 2]; 2]>,
    notation: Notation,
    tol: Tol,
) -> Option<Step<f64>> {
    let forms = |step: &Step<f64>| {
        // Which kind of side a fillet has: the forms that its legs do not
        // tell apart.
        let sides = match step {
            Step::FilletOne(fillet) => Some((
                matches!(fillet.from(), FilletFrom::Ahead),
                core::mem::discriminant(&ToForm::from(&fillet.to())),
            )),
            _ => None,
        };
        (legs(step).map(|leg| leg.map(Leg::form)), sides)
    };
    (forms(was.step) != forms(now))
        .then(|| placed((*now, read), Some(was), around, within, notation, tol))
}

/// **Whether `steps`, a loop, draw with nothing refused**, a chain still
/// open among them ([`Standing::Clean`]).
#[must_use]
pub fn stands_clean(steps: &[Step<f64>], tol: Tol) -> bool {
    let room = Site::of(steps, &[], None, tol).room;
    Standing::of(steps, tol, 0.01 * room) == Standing::Clean
}

/// **How a loop stands under its preview**, worst last: what a placing
/// may not make worse ([`placed`]). A chain that has not closed yet
/// stands clean: it is still being written.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Standing {
    Clean,
    Invalid,
    Refused,
}

impl Standing {
    fn of(steps: &[Step<f64>], tol: Tol, chord: f64) -> Self {
        match preview(profile_plane(), &[steps.to_vec()], tol, chord) {
            Err(error) if error.is_unfinished() => Self::Clean,
            Err(_) => Self::Refused,
            Ok(drawn) => match drawn.hold() {
                None | Some(PreviewHold::Unfinished(_)) => Self::Clean,
                Some(PreviewHold::Invalid(_)) => Self::Invalid,
                Some(PreviewHold::Refusal(_)) => Self::Refused,
            },
        }
    }
}

/// **Which way a placed leg leaves the pen at a chain's open end**,
/// against the heading there.
#[derive(Clone, Copy, Debug)]
enum Aim {
    Left,
    Ahead,
    Right,
}

/// **One way of placing a step's numbers** ([`placed`]): where an
/// open-ended leg heads, which side a bend or an arc takes, the share
/// of the room it takes, and whether a point that lands on the chain's
/// start is written as the start.
#[derive(Clone, Copy, Debug)]
struct Placing {
    aim: Aim,
    /// `1.0` turns an arc left and bends a point it runs to out of the
    /// loop, `-1.0` the other ways.
    side: f64,
    share: f64,
    snap: bool,
}

impl Placing {
    const FIRST: Self = Self {
        aim: Aim::Left,
        side: 1.0,
        share: 1.0,
        snap: true,
    };

    /// Every placing, in the order they are tried: the first, then the
    /// other side, the other aims, smaller by a half and a tenth, and
    /// last the first with a point on the start left a point.
    fn all() -> impl Iterator<Item = Self> {
        [1.0, 0.5, 0.1]
            .into_iter()
            .flat_map(|share| {
                [Aim::Left, Aim::Ahead, Aim::Right]
                    .into_iter()
                    .flat_map(move |aim| {
                        [1.0, -1.0].into_iter().map(move |side| Self {
                            aim,
                            side,
                            share,
                            snap: true,
                        })
                    })
            })
            .chain([Self {
                snap: false,
                ..Self::FIRST
            }])
    }
}

/// **The round numbers a placed step's are written at** ([`placed`]):
/// each kind of number at a power of ten of its own unit, and `None` at
/// what the geometry gives.
#[derive(Clone, Copy, Debug)]
struct Grid {
    notation: Notation,
    /// The power of ten of the length unit.
    length: Option<i32>,
}

impl Grid {
    /// A direction's own power of ten, in its angle's unit or as a bare
    /// number: only what the arithmetic left after the number it meant,
    /// since a direction bound along a leg has to run along it.
    const DIRECTION: i32 = -9;

    fn at(self, value: f64, unit: Option<UnitDef>, power: i32) -> f64 {
        if self.length.is_none() {
            return value;
        }
        let shown = crate::props::shown_in(unit, value);
        crate::props::authored_in(unit, crate::props::round_at(shown, power))
    }

    fn coordinate(self, metres: f64) -> f64 {
        let unit = self.notation.length.def();
        self.length
            .map_or(metres, |power| self.at(metres, Some(unit), power))
    }

    fn point(self, at: [f64; 2]) -> Point2<f64> {
        Point2::from_array(at.map(|each| self.coordinate(each)))
    }

    /// A size, which rounds to no other sign and never to nothing.
    fn size(self, metres: f64) -> f64 {
        Some(self.coordinate(metres))
            .filter(|&round| round != 0.0)
            .unwrap_or(metres)
    }

    fn angle(self, radians: f64) -> f64 {
        self.at(radians, Some(self.notation.angle.def()), Self::DIRECTION)
    }

    fn direction(self, component: f64) -> f64 {
        self.at(component, None, Self::DIRECTION)
    }

    /// How near a point stands to another to be the same one here.
    fn same(self, room: f64) -> f64 {
        let half = self.length.map_or(0.0, |power| {
            0.5 * crate::props::from_written(10.0_f64.powi(power), self.notation.length.def())
        });
        half.max(1.0e-9 * room)
    }
}

/// **An arc known by its end and the direction it leaves along**, in what
/// each arc mode writes of it ([`Site::aimed`]).
#[derive(Clone, Copy, Debug)]
struct Aimed {
    bulge: f64,
    /// The point halfway along it.
    through: [f64; 2],
    centre: [f64; 2],
    winding: ArcSweep,
}

/// **What is drawn around a row** ([`placed`]): where the chain before
/// it ends and heads, where the leg after it ends, where the chain
/// starts, which way the loop winds, and how much room there is.
struct Site {
    /// The end of the chain before the row, if it draws one.
    pen: Option<[f64; 2]>,
    /// The direction a leg leaves the pen along, unit length.
    heading: Option<[f64; 2]>,
    /// Whether a step bound that direction, rather than the leg before
    /// arriving along it.
    bound: bool,
    /// The end of the leg after the row: the first step after it that
    /// moves the pen, or the chain's start where the loop closes first.
    next: Option<[f64; 2]>,
    /// Where the chain starts, once it has a point.
    start: Option<[f64; 2]>,
    /// The length of the chain's last leg before the row.
    last_leg: Option<f64>,
    /// The length of its last straight leg before the row.
    last_straight: Option<f64>,
    /// Whether the loop drawn without the row winds counter-clockwise.
    ccw: bool,
    /// Where a loop with nothing before it is placed.
    centre: [f64; 2],
    /// The size of what is drawn: the loop's own, else the profile's,
    /// else [`NOTHING_DRAWN`] — a length that sits inside it.
    room: f64,
}

impl Site {
    fn of(
        before: &[Step<f64>],
        after: &[Step<f64>],
        within: Option<[[f64; 2]; 2]>,
        tol: Tol,
    ) -> Self {
        let pen = |steps: &[Step<f64>]| {
            pncad::profile::path::program::pen(steps, None, tol)
                .ok()
                .flatten()
                .map(|tip| ([tip.at.x, tip.at.y], tip.heading))
        };
        let here = pen(before);
        let start = (1..=before.len()).find_map(|k| pen(&before[..k]).map(|(at, _)| at));
        // The steps after the row up to the first that moves the pen: a
        // turn, a direction, a fillet's open arrival or a declaration
        // draws no leg, and splitting at it would place a step on its
        // own end.
        let next = (1..=after.len()).find_map(|k| {
            let through: Vec<Step<f64>> = before.iter().chain(&after[..k]).copied().collect();
            match pen(&through) {
                Some((at, _)) if Some(at) != here.map(|(here, _)| here) => Some(Some(at)),
                Some(_) => None,
                None => replay(&through, tol).is_ok().then_some(start),
            }
        });
        // The loop's leg ends without the row, for which way it winds
        // and how much room it takes.
        let whole: Vec<Step<f64>> = before.iter().chain(after).copied().collect();
        let points: Vec<[f64; 2]> = (1..=whole.len())
            .filter_map(|k| pen(&whole[..k]).map(|(at, _)| at))
            .collect();
        let area: f64 = points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum();
        let room = span(points.iter().map(|&at| [at, at]))
            .and_then(longer_side)
            .map(|side| 0.5 * side)
            .or_else(|| within.and_then(longer_side).map(|side| SCALED_SHARE * side))
            .unwrap_or(NOTHING_DRAWN);
        let centre = within.map_or([0.0, 0.0], |[lo, hi]| {
            [
                pncad::geom::mid_param(lo[0], hi[0]),
                pncad::geom::mid_param(lo[1], hi[1]),
            ]
        });
        // The chain's last leg, from the leg end before the pen's: a turn,
        // a direction or a declaration after it leaves the pen where it was.
        let last_leg = here.and_then(|(to, _)| {
            (1..before.len())
                .rev()
                .filter_map(|k| pen(&before[..k]))
                .map(|(from, _)| libm::hypot(to[0] - from[0], to[1] - from[1]))
                .find(|length| length.is_finite() && *length > 0.0)
        });
        let last_straight = (1..before.len())
            .rev()
            .filter(|&k| {
                matches!(
                    before[k],
                    Step::Line(_) | Step::LineTo(_) | Step::LineToCoordinate { .. }
                )
            })
            .find_map(|k| pen(&before[..k]).zip(pen(&before[..=k])))
            .map(|((from, _), (to, _))| libm::hypot(to[0] - from[0], to[1] - from[1]))
            .filter(|length| length.is_finite() && *length > 0.0);
        Self {
            last_leg,
            last_straight,
            pen: here.map(|(at, _)| at),
            heading: here
                .and_then(|(_, heading)| heading)
                .and_then(|ray| unit([ray.get().x, ray.get().y])),
            bound: matches!(
                tip_state_at(before, before.len(), tol),
                Some(TipState::DirectedPlain | TipState::DirectedIncoming)
            ),
            next: next.flatten(),
            start,
            ccw: area >= 0.0,
            centre,
            room,
        }
    }

    /// **The grids a step here is written on**, in the order they are
    /// tried ([`placed`]): the least power of ten of the length unit that
    /// is at least a hundredth of the length the step sits at, two a
    /// thousand times finer each, and no grid.
    fn grids(&self, notation: Notation) -> [Grid; 4] {
        let sits = self
            .last_leg
            .map_or(self.size(), |leg| leg.min(self.size()))
            .min(self.room);
        let hundredth = notation.length.def().quotient(0.01 * sits);
        let coarse = Some(libm::log10(hundredth))
            .filter(|power| power.is_finite())
            // A hundredth that float noise puts a hair over a power of
            // ten is that power.
            .map(|power| (power - 1.0e-9).ceil() as i32);
        [Some(0), Some(-3), Some(-6), None].map(|finer: Option<i32>| Grid {
            notation,
            length: coarse.zip(finer).map(|(power, finer)| power + finer),
        })
    }

    /// **`at`, a round step of `grid` from the pen in each coordinate**,
    /// so a leg level with the axes stays level wherever the chain
    /// starts: a coordinate that moves by nothing on the grid is the
    /// pen's own. With no pen, `at` itself on the grid.
    fn landing(&self, grid: Grid, at: [f64; 2]) -> Point2<f64> {
        let Some(pen) = self.pen.filter(|_| grid.length.is_some()) else {
            return grid.point(at);
        };
        let unit = grid.notation.length.def();
        Point2::from_array([0, 1].map(|axis| {
            let moved = grid.coordinate(at[axis] - pen[axis]);
            if moved == 0.0 {
                pen[axis]
            } else {
                crate::props::counted(pen[axis] + moved, unit)
            }
        }))
    }

    /// **`shape` as a path goes on by it** from where the pen is and the
    /// way it heads, `None` for a step that does not go on along the
    /// heading: a straight leg as long as the last straight one, and an
    /// arc a quarter turn to the left, or the way `turns` says, at
    /// [`PATH_BEND`], whatever leg it follows. By a length or an angle where
    /// the step takes one.
    fn path_step(&self, shape: Step<f64>, turns: Option<ArcSide>, grid: Grid) -> Option<Step<f64>> {
        use core::f64::consts::FRAC_PI_2;
        let (r, side) = (grid.size(PATH_BEND), turns.unwrap_or(ArcSide::Left));
        Some(match shape {
            Step::Line(_) => Step::Line(grid.size(self.last_straight.unwrap_or(NOTHING_DRAWN))),
            Step::ArcTo(ArcData::Sweep { .. }) => Step::ArcTo(ArcData::Sweep {
                r,
                side,
                angle: FRAC_PI_2,
            }),
            Step::ArcTo(ArcData::ArcLen { .. }) => Step::ArcTo(ArcData::ArcLen {
                r,
                side,
                len: grid.size(PATH_BEND * FRAC_PI_2),
            }),
            Step::ArcTo(ArcData::End {
                target: Target::Point(_),
            }) => {
                let ([x, y], [dx, dy]) = (self.pen?, self.heading?);
                let across = match side {
                    ArcSide::Left => PATH_BEND,
                    ArcSide::Right => -PATH_BEND,
                };
                let end = [
                    x + PATH_BEND * dx - across * dy,
                    y + PATH_BEND * dy + across * dx,
                ];
                Step::ArcTo(ArcData::End {
                    target: Target::Point(self.landing(grid, end)),
                })
            }
            _ => return None,
        })
    }

    /// Where `at` stands.
    fn at(&self, at: Target<f64>) -> Option<[f64; 2]> {
        match at {
            Target::Point(p) => Some([p.x, p.y]),
            Target::Start | Target::StartArriving => self.start,
        }
    }

    /// **Where the heading takes a leg whose end has `at` for its
    /// coordinate on `axis`**, which it keeps exactly.
    fn until(&self, axis: CoordinateAxis, at: f64) -> Option<Point2<f64>> {
        let ([x, y], [dx, dy]) = (self.pen?, self.heading?);
        let (reach, end) = match axis {
            CoordinateAxis::X => {
                let reach = (at - x) / dx;
                (reach, [at, y + reach * dy])
            }
            CoordinateAxis::Y => {
                let reach = (at - y) / dy;
                (reach, [x + reach * dx, at])
            }
        };
        (reach.is_finite() && reach > 0.0).then_some(Point2::from_array(end))
    }

    /// The axis that the heading covers more of.
    fn along(&self) -> CoordinateAxis {
        match self.heading {
            Some([dx, dy]) if dx.abs() < dy.abs() => CoordinateAxis::Y,
            _ => CoordinateAxis::X,
        }
    }

    /// **The way `leg`, one that starts at the pen, turns**: a through
    /// point says it by the side of the chord it stands on.
    fn turns(&self, leg: Leg) -> Option<ArcSide> {
        let Leg::Arc(ArcData::Via { q, target }) = leg else {
            return leg.turns();
        };
        let [pen, to] = [self.pen?, self.at(target)?].map(Point2::from_array);
        let bulge = pncad::profile::bulge_from_via(pen, q, to);
        (bulge > 0.0)
            .then_some(ArcSide::Left)
            .or_else(|| (bulge < 0.0).then_some(ArcSide::Right))
    }

    /// `shape`, its numbers set by `placing` and written on `grid`. A leg
    /// runs to the end that `kept` has for it, where that is of the same
    /// form, and turns the way it says.
    fn place(
        &self,
        shape: Step<f64>,
        kept: [KeptLeg; 2],
        placing: Placing,
        grid: Grid,
    ) -> Step<f64> {
        let mut step = shape;
        let size = grid.size(placing.share * self.size());
        let side = |nth: usize| {
            kept[nth].turns.unwrap_or(if placing.side > 0.0 {
                ArcSide::Left
            } else {
                ArcSide::Right
            })
        };
        // The bulge of an arc that turns that way.
        let bulging = |nth, b: f64| match side(nth) {
            ArcSide::Left => b.abs(),
            ArcSide::Right => -b.abs(),
        };
        let ahead = match step {
            Step::LineTo(_) | Step::LineToCoordinate { .. } => self.bound,
            _ => false,
        };
        let target = self.target(placing, ahead);
        // The end's coordinates, for what is placed against it.
        let point_at = |nth: usize, at: &mut Target<f64>, target: [f64; 2]| {
            if let Some(end) = kept[nth].end.filter(|end| end.kind() == at.kind()) {
                *at = end;
            } else if let Target::Point(p) = at {
                // About a kept centre, an end stands as far from it as the
                // pen does.
                let target = (kept[nth].centre)
                    .and_then(|c| level(c, self.pen(), target))
                    .unwrap_or(target);
                *p = self.landing(grid, target);
                if self.start.is_some_and(|start| {
                    placing.snap
                        && libm::hypot(target[0] - start[0], target[1] - start[1])
                            <= grid.same(self.room)
                }) {
                    *at = Target::Start;
                }
            }
            self.at(*at).unwrap_or(target)
        };
        // An arc that a fillet rounds off ends short of where the step does.
        let first = match (&step, self.split()) {
            (Step::FilletOne(_), Some((pen, ..))) => [0, 1].map(|k| 0.5 * (pen[k] + target[k])),
            _ => target,
        };
        let point = |nth: usize, at: &mut Target<f64>| point_at(nth, at, first);
        // A centre midway from the pen to the end: a half circle's, and
        // a half ellipse's whatever its stretch.
        let middle = |target: [f64; 2]| {
            let [x, y] = self.pen();
            [
                pncad::geom::mid_param(x, target[0]),
                pncad::geom::mid_param(y, target[1]),
            ]
        };
        // An arc leg off a bound direction leaves along it, so its shape
        // is what its end says, off the grid, whose nearest point would
        // turn the departure.
        let determined = self.determines(&shape);
        let aimed = |at: &Target<f64>| {
            (self.at(*at))
                .and_then(|to| self.aimed(to))
                .filter(|_| determined)
        };
        let spec = |nth: usize, spec: &mut ArcData<f64>| match spec {
            ArcData::Radius { r, side: s } => {
                *r = size;
                *s = side(nth);
            }
            ArcData::Sweep { r, side: s, .. } => {
                *r = size;
                *s = side(nth);
            }
            ArcData::ArcLen { r, len, side: s } => {
                *r = size;
                *len = size;
                *s = side(nth);
            }
            ArcData::Bulge { target: at, b } => {
                point(nth, at);
                *b = (aimed(at).map(|arc| arc.bulge).filter(|b| b.is_finite()))
                    .unwrap_or(bulging(nth, *b));
            }
            ArcData::Via { q, target: at } => {
                let target = point(nth, at);
                *q = aimed(at)
                    .filter(|arc| arc.through.iter().all(|x| x.is_finite()))
                    .map_or_else(
                        || {
                            let b = bulging(nth, FRESH_BULGE);
                            self.landing(grid, halfway(self.pen(), target, b))
                        },
                        |arc| Point2::from_array(arc.through),
                    );
            }
            ArcData::Center {
                c,
                target: at,
                winding,
            } => {
                let target = point(nth, at);
                (*c, *winding) = aimed(at)
                    .filter(|arc| arc.centre.iter().all(|x| x.is_finite()))
                    .map_or_else(
                        || (self.landing(grid, middle(target)), winding_to(side(nth))),
                        |arc| (Point2::from_array(arc.centre), arc.winding),
                    );
            }
            ArcData::End { target: at } => {
                point(nth, at);
            }
        };
        let corner = grid.size(placing.share * self.corner());
        // The way a direction-binding step points: along the leg it
        // splits, so the step after it still runs along it; off an
        // open end, where the placed leg would aim.
        let toward = self.toward(placing);
        match &mut step {
            Step::Start(at) | Step::At(at) => *at = grid.point(self.centre),
            Step::Angle(theta) => {
                *theta = grid.angle(pncad::geom::Azimuth::of(toward[1], toward[0]).near(0.0));
            }
            Step::Toward { dx, dy } => {
                *dx = grid.direction(toward[0]);
                *dy = grid.direction(toward[1]);
            }
            Step::Turn(angle) => {
                *angle = match (self.split(), self.heading) {
                    (Some(_), Some(h)) => grid.angle(
                        pncad::geom::Azimuth::of(
                            h[0] * toward[1] - h[1] * toward[0],
                            h[0] * toward[0] + h[1] * toward[1],
                        )
                        .near(0.0),
                    ),
                    _ => placing.side * core::f64::consts::FRAC_PI_2,
                };
            }
            Step::Line(len) => *len = size,
            Step::LineTo(at) => {
                point(0, at);
            }
            Step::ArcOnto(at) => {
                let mut end = end_of(at);
                let near = point(0, &mut end);
                let to = match end {
                    Target::Point(p) => [p.x, p.y],
                    Target::Start | Target::StartArriving => self.start.unwrap_or(near),
                };
                let dir = at.dir().unwrap_or_else(fresh_direction);
                *at = ending(end, self.arriving(to, dir, side(0), grid));
            }
            Step::LineToCoordinate { axis, at } => {
                let end = match kept[0].end {
                    Some(Target::Point(end)) => end,
                    _ => self.landing(grid, target),
                };
                *at = match axis {
                    CoordinateAxis::X => end.x,
                    CoordinateAxis::Y => end.y,
                };
            }
            Step::FarEndTo(at) => *at = self.landing(grid, target),
            Step::ArcTo(arc) => spec(0, arc),
            Step::EllipseTo {
                c,
                along,
                winding,
                target: at,
                ..
            } => {
                // Off the grid, whose nearest point would put the end off
                // the ellipse.
                *c = Point2::from_array(middle(point(0, at)));
                *winding = winding_to(side(0));
                // A bound direction is the one the arc has to leave along,
                // and a half ellipse stretched along it does where its end
                // stands square to it.
                if let Some([dx, dy]) = self.heading.filter(|_| self.bound) {
                    *along = Vec2::new(dx, dy);
                }
            }
            Step::Fillet { radius } => *radius = corner,
            Step::FilletOne(fillet) => {
                let mut from = fillet.from();
                if let FilletFrom::Arc(arc) = &mut from {
                    spec(0, arc);
                }
                let (nth, [at, along]) = match &from {
                    FilletFrom::Ahead => (0, [self.pen(), self.heading.unwrap_or([1.0, 0.0])]),
                    FilletFrom::Arc(arc) => (1, self.leaves(arc)),
                };
                // The corner, past where the first side is written to. An
                // arc runs on no farther than the fillet needs.
                let reach = match from {
                    FilletFrom::Ahead => size.max(2.0 * corner),
                    FilletFrom::Arc(_) => 2.0 * corner,
                };
                let at = [at[0] + reach * along[0], at[1] + reach * along[1]];
                let bend = if placing.side > 0.0 { 1.0 } else { -1.0 };
                let square = [-bend * along[1], bend * along[0]];
                let aim = self
                    .split()
                    .map_or([at[0] + size * square[0], at[1] + size * square[1]], |_| {
                        target
                    });
                let mut to = fillet.to();
                let starts = self.arrival(&mut to, (at, square), side(nth), grid, &|end| {
                    point_at(nth, end, aim)
                });
                let turn = along[0] * starts[1] - along[1] * starts[0];
                let turns = if turn < 0.0 {
                    ArcSide::Right
                } else {
                    ArcSide::Left
                };
                *fillet = Rounding::between(from, corner, kept[0].rounds.unwrap_or(turns), to);
            }
            Step::FilletArc { radius, spec: arc } | Step::ArcFillet { spec: arc, radius } => {
                *radius = corner;
                spec(0, arc);
            }
            Step::ArcFilletArc {
                spec: arc,
                radius,
                spec2,
            } => {
                *radius = corner;
                spec(0, arc);
                spec(1, spec2);
            }
            Step::Circle { centre, radius } | Step::CircleSplit { centre, radius, .. } => {
                *centre = grid.point(self.centre);
                *radius = grid.size(0.5 * placing.share * self.room);
            }
            Step::Ellipse { centre, a, b, .. } => {
                *centre = grid.point(self.centre);
                *a = grid.size(0.5 * placing.share * self.room);
                *b = 0.5 * *a;
            }
            Step::Rectangle {
                centre,
                width,
                height,
            } => {
                *centre = grid.point(self.centre);
                *width = grid.size(placing.share * self.room);
                *height = grid.size(placing.share * self.room);
            }
            // No number of its own to place.
            Step::Tangent | Step::Cusp | Step::CloseTo => {}
        }
        step
    }

    /// **Where an arc leg from the pen ends and the way it leaves that
    /// end.** One with no end is taken where it starts.
    fn leaves(&self, arc: &ArcData<f64>) -> [[f64; 2]; 2] {
        let pen = self.pen();
        let heading = self.heading.unwrap_or([1.0, 0.0]);
        // Off a chord, by half the turn from it.
        let off = |end: [f64; 2], half: f64| {
            let chord = unit([end[0] - pen[0], end[1] - pen[1]]).unwrap_or(heading);
            [end, turned(chord, half)]
        };
        let swept = |r: f64, side: ArcSide, angle: f64| {
            let s = if side == ArcSide::Left { 1.0 } else { -1.0 };
            let chord = turned(heading, 0.5 * s * angle);
            let length = 2.0 * r * pncad::geom_core::Real::sin(0.5 * angle);
            let end = [pen[0] + length * chord[0], pen[1] + length * chord[1]];
            [end, turned(heading, s * angle)]
        };
        let end = |target| self.at(target).unwrap_or(pen);
        match *arc {
            ArcData::Radius { .. } => [pen, heading],
            ArcData::Bulge { target, b } => off(end(target), 2.0 * pncad::geom_core::Real::atan(b)),
            ArcData::Via { q, target } => {
                let to = end(target);
                let [from, at] = [pen, to].map(Point2::from_array);
                off(
                    to,
                    2.0 * pncad::geom_core::Real::atan(pncad::profile::bulge_from_via(from, q, at)),
                )
            }
            ArcData::Center { c, winding, target } => {
                let to = end(target);
                let s = if winding == ArcSweep::Ccw { 1.0 } else { -1.0 };
                let spoke = unit([to[0] - c.x, to[1] - c.y]).unwrap_or(heading);
                [to, [-s * spoke[1], s * spoke[0]]]
            }
            ArcData::Sweep { r, side, angle } => swept(r, side, angle),
            ArcData::ArcLen { r, side, len } => swept(r, side, len / r),
            ArcData::End { target } => {
                let to = end(target);
                let chord = unit([to[0] - pen[0], to[1] - pen[1]]).unwrap_or(heading);
                let twice = 2.0 * (heading[0] * chord[0] + heading[1] * chord[1]);
                [
                    to,
                    [twice * chord[0] - heading[0], twice * chord[1] - heading[1]],
                ]
            }
        }
    }

    /// **`to` placed from a corner at `at`**, an arc that turns to
    /// `side` where it is one: its end where `end` puts it, and
    /// its line or arc through the corner. `square` is the direction it
    /// leaves the corner along where nothing says another. The answer is
    /// the one it leaves it along.
    fn arrival(
        &self,
        to: &mut FilletTo<f64>,
        (at, square): ([f64; 2], [f64; 2]),
        side: ArcSide,
        grid: Grid,
        end: &dyn Fn(&mut Target<f64>) -> [f64; 2],
    ) -> [f64; 2] {
        // A line from the corner to the end, and an arc about a third of a
        // half turn long.
        let chord = |end: [f64; 2]| {
            let way = unit([end[0] - at[0], end[1] - at[1]]).unwrap_or(square);
            // What the grid moved the end by turns nothing.
            let off = way[0] * square[1] - way[1] * square[0];
            let level = off.abs() < 1.0e-6 && way[0] * square[0] + way[1] * square[1] > 0.0;
            if level { square } else { way }
        };
        let bulge = match side {
            ArcSide::Left => ARRIVAL_BULGE,
            ArcSide::Right => -ARRIVAL_BULGE,
        };
        let half = 2.0 * pncad::geom_core::Real::atan(bulge);
        let arc_to = |end: [f64; 2]| {
            let turn = winding_to(side);
            let [from, to] = [at, end].map(Point2::from_array);
            pncad::geom_core::Arc2::from_chord(from, to, bulge, turn)
        };
        match to {
            FilletTo::Line(LineArrival::Along { p, dir }) => {
                let mut target = Target::Point(*p);
                let to = end(&mut target);
                *p = Point2::from_array(to);
                *dir = written_along(*dir, chord(to), grid);
                chord(to)
            }
            FilletTo::Line(LineArrival::EndsAt(target)) => directed_end(target, end, grid, chord).1,
            FilletTo::Arc(ArcArrival::Center { c, winding, target }) => {
                let to = end(target);
                *c = self.landing(grid, arc_to(to).centre.to_array());
                *winding = winding_to(side);
                turned(chord(to), -half)
            }
            FilletTo::Arc(ArcArrival::Radius { r, side: s, p, dir }) => {
                let mut target = Target::Point(*p);
                let to = end(&mut target);
                *p = Point2::from_array(to);
                *r = grid.size(arc_to(to).radius);
                *s = side;
                *dir = written_along(*dir, turned(chord(to), half), grid);
                turned(chord(to), -half)
            }
            FilletTo::Arc(ArcArrival::Via { q, end: target }) => {
                let (to, _) = directed_end(target, end, grid, |to| turned(chord(to), half));
                *q = self.landing(grid, halfway(at, to, bulge));
                turned(chord(to), -half)
            }
        }
    }

    /// **The unit direction a direction-binding step binds**: the leg
    /// the row splits, else the way `placing` aims off the open end.
    fn toward(&self, placing: Placing) -> [f64; 2] {
        if let Some((_, leg, length)) = self.split() {
            return [leg[0] / length, leg[1] / length];
        }
        let pen = self.pen();
        let at = self.target(placing, false);
        unit([at[0] - pen[0], at[1] - pen[1]]).unwrap_or([1.0, 0.0])
    }

    /// **The direction an `arc onto` arrives at `to` along**, in `form`'s
    /// form. Off a bound direction it is the one whose arc leaves along
    /// that, the direction reflected across the chord, and stands off the
    /// grid, whose nearest one would turn the departure; else a quarter
    /// turn's, bending to `side`.
    fn arriving(
        &self,
        to: [f64; 2],
        form: Direction<f64>,
        side: ArcSide,
        grid: Grid,
    ) -> Direction<f64> {
        let pen = self.pen();
        let [cx, cy] = unit([to[0] - pen[0], to[1] - pen[1]]).unwrap_or([1.0, 0.0]);
        let bound = self.heading.filter(|_| self.bound);
        let [dx, dy] = match bound {
            Some([hx, hy]) => {
                let twice = 2.0 * (hx * cx + hy * cy);
                [twice * cx - hx, twice * cy - hy]
            }
            None => match side {
                ArcSide::Left => [cx - cy, cy + cx],
                ArcSide::Right => [cx + cy, cy - cx],
            },
        };
        match form {
            Direction::Angle(_) => {
                let theta = pncad::geom::Azimuth::of(dy, dx).near(0.0);
                Direction::Angle(match bound {
                    Some(_) => theta,
                    None => grid.angle(theta),
                })
            }
            Direction::Toward { .. } => match bound {
                Some(_) => Direction::Toward { dx, dy },
                None => Direction::Toward {
                    dx: grid.direction(dx),
                    dy: grid.direction(dy),
                },
            },
        }
    }

    /// **Whether the direction bound here and `shape`'s end say all of
    /// it**: an `arc_onto`, or an arc leg from the pen in a mode that fixes
    /// its own departure, which the tip checks against that direction: an
    /// `arc_to`'s, or the one that a fillet rounds off.
    fn determines(&self, shape: &Step<f64>) -> bool {
        let arc = match shape {
            Step::ArcOnto(_) => return self.bound,
            Step::ArcTo(arc) => *arc,
            Step::FilletOne(fillet) => match fillet.from() {
                FilletFrom::Arc(arc) => arc,
                FilletFrom::Ahead => return false,
            },
            _ => return false,
        };
        self.bound
            && matches!(
                arc,
                ArcData::Bulge { .. } | ArcData::Via { .. } | ArcData::Center { .. }
            )
    }

    /// **The arc that leaves along the bound direction to `to`**, in what
    /// each mode writes of it. Where `to` stands on that direction's line
    /// it is straight ahead, a bulge of zero about no finite centre, and
    /// behind the tip no number is finite. `None` where no direction is
    /// bound.
    fn aimed(&self, to: [f64; 2]) -> Option<Aimed> {
        let ([x, y], [hx, hy]) = (self.pen?, self.heading.filter(|_| self.bound)?);
        let (dx, dy) = (to[0] - x, to[1] - y);
        let chord = libm::hypot(dx, dy);
        let along = hx * dx + hy * dy;
        // What the arithmetic leaves of a target on the line is none.
        let across = Some(hx * dy - hy * dx)
            .filter(|across| across.abs() > 1.0e-12 * chord)
            .unwrap_or(0.0);
        // Half the sweep is the turn from the direction to the chord.
        let bulge = across / (chord + along);
        let off = 0.5 * along / across;
        Some(Aimed {
            bulge,
            through: halfway([x, y], to, bulge),
            centre: [x + 0.5 * dx - off * dy, y + 0.5 * dy + off * dx],
            winding: if across > 0.0 {
                ArcSweep::Ccw
            } else {
                ArcSweep::Cw
            },
        })
    }

    /// Where the step starts: the chain's end, else where a loop starts.
    fn pen(&self) -> [f64; 2] {
        self.pen.unwrap_or(self.centre)
    }

    /// The leg the row splits, where a step follows it.
    fn split(&self) -> Option<([f64; 2], [f64; 2], f64)> {
        let (pen, next) = (self.pen?, self.next?);
        let leg = [next[0] - pen[0], next[1] - pen[1]];
        let length = libm::hypot(leg[0], leg[1]);
        (length.is_finite() && length > 0.0).then_some((pen, leg, length))
    }

    /// **The length a step sits at**: half the leg it splits, else the
    /// room around it.
    fn size(&self) -> f64 {
        self.split()
            .map_or(self.room, |(_, _, length)| 0.5 * length)
    }

    /// **A fillet's radius at the row**: [`SCALED_SHARE`] of the length
    /// a step sits at there ([`Self::size`]), or of the leg the corner
    /// ends, whichever is shorter, so it fits the legs beside it.
    fn corner(&self) -> f64 {
        SCALED_SHARE
            * self
                .last_leg
                .map_or(self.size(), |leg| leg.min(self.size()))
    }

    /// **The point a step runs to** ([`placed`]) — along the heading,
    /// `ahead`, for a step that may land only on its ray.
    fn target(&self, placing: Placing, ahead: bool) -> [f64; 2] {
        let pen = self.pen();
        let heading = self.heading.unwrap_or([0.0, -1.0]);
        if let Some((pen, leg, length)) = self.split() {
            if ahead {
                let reach = 0.5 * placing.share * length;
                return [pen[0] + reach * heading[0], pen[1] + reach * heading[1]];
            }
            // Outward is right of the way a counter-clockwise loop runs.
            let out = if self.ccw {
                [leg[1], -leg[0]]
            } else {
                [-leg[1], leg[0]]
            };
            let bend = placing.side * SCALED_SHARE * placing.share;
            return [
                pen[0] + 0.5 * leg[0] + bend * out[0],
                pen[1] + 0.5 * leg[1] + bend * out[1],
            ];
        }
        let [dx, dy] = match (ahead, placing.aim) {
            (true, _) | (false, Aim::Ahead) => heading,
            (false, Aim::Left) => [-heading[1], heading[0]],
            (false, Aim::Right) => [heading[1], -heading[0]],
        };
        let reach = placing.share * self.last_leg.unwrap_or(self.room);
        [pen[0] + reach * dx, pen[1] + reach * dy]
    }
}

/// The bulge of the arc that a placed fillet arrives on.
const ARRIVAL_BULGE: f64 = 0.3;

/// `v` turned by `angle`.
fn turned([x, y]: [f64; 2], angle: f64) -> [f64; 2] {
    let (s, c) = (
        pncad::geom_core::Real::sin(angle),
        pncad::geom_core::Real::cos(angle),
    );
    [c * x - s * y, s * x + c * y]
}

/// The unit direction `way` in `form`'s form, written on `grid`.
fn written_along(form: Direction<f64>, way: [f64; 2], grid: Grid) -> Direction<f64> {
    match form {
        Direction::Angle(_) => {
            Direction::Angle(grid.angle(pncad::geom::Azimuth::of(way[1], way[0]).near(0.0)))
        }
        Direction::Toward { .. } => Direction::Toward {
            dx: grid.direction(way[0]),
            dy: grid.direction(way[1]),
        },
    }
}

/// `target` ended where `end` puts it, arrived at the `way` that its end
/// asks for, and the two.
fn directed_end(
    target: &mut DirectedTarget<f64>,
    end: &dyn Fn(&mut Target<f64>) -> [f64; 2],
    grid: Grid,
    way: impl Fn([f64; 2]) -> [f64; 2],
) -> ([f64; 2], [f64; 2]) {
    let mut at = end_of(target);
    let to = end(&mut at);
    let dir = target.dir().unwrap_or_else(fresh_direction);
    *target = ending(at, written_along(dir, way(to), grid));
    (to, way(to))
}

/// The point halfway along the arc of `bulge` between two points.
fn halfway(from: [f64; 2], to: [f64; 2], bulge: f64) -> [f64; 2] {
    let [from, to] = [from, to].map(Point2::from_array);
    let turn = if bulge < 0.0 {
        ArcSweep::Cw
    } else {
        ArcSweep::Ccw
    };
    let arc = pncad::geom_core::Arc2::from_chord(from, to, bulge, turn);
    arc.apex(from, to).to_array()
}

/// The point as far from `c` as `from` is, on the way to `toward`.
fn level(c: [f64; 2], from: [f64; 2], toward: [f64; 2]) -> Option<[f64; 2]> {
    let r = libm::hypot(from[0] - c[0], from[1] - c[1]);
    let [dx, dy] = unit([toward[0] - c[0], toward[1] - c[1]])?;
    Some([c[0] + r * dx, c[1] + r * dy])
}

/// `v` scaled to unit length; `None` for a zero or non-finite one.
fn unit([x, y]: [f64; 2]) -> Option<[f64; 2]> {
    let length = libm::hypot(x, y);
    (length.is_finite() && length > 0.0).then(|| [x / length, y / length])
}

/// The first form `forms` admits, as a spec: its mode's starting
/// numbers ([`fresh_arc`]) at its first admitted target form.
pub fn fresh_spec(forms: &SpecForms) -> Option<ArcData<f64>> {
    let &(mode, _) = forms.forms().first()?;
    Some(fresh_arc_in(mode, forms))
}

/// [`fresh_arc`] of `mode`, its target set to the first form `forms`
/// admits for that mode — so switching a spec's mode lands on a
/// well-typed (mode, target) pair when one exists.
pub fn fresh_arc_in(mode: ArcMode, forms: &SpecForms) -> ArcData<f64> {
    let mut spec = fresh_arc(mode);
    if let (Some(kind), Some(target)) = (forms.targets(mode).next(), spec.target_mut()) {
        *target = fresh_target(kind);
    }
    spec
}

/// One replay refusal as this module's own, naming the loop it came
/// from.
pub(crate) fn replay_refusal(loop_: usize, error: &ReplayError<f64>) -> PreviewError {
    let read = error.vocabulary().read_as();
    match error.kind {
        ReplayErrorKind::Transition { state, verb } => PreviewError::Transition {
            loop_,
            step: error.step(),
            state,
            verb,
            after: error.after(),
            read,
        },
        ReplayErrorKind::Path(ref source) => PreviewError::Geometry {
            loop_,
            step: error.step(),
            kind: source.kind(),
            read,
            rendered: pncad::geom_core::Sentence::new(source.clone()),
        },
    }
}

/// **The most points one flattened arc is allowed**, which is a cap
/// an ordinary arc reaches: a full circle needs `π·√(r / 2δ)` points
/// to sag less than `δ`, so at the δ a session opens on
/// ([`crate::scene::INITIAL_DELTA`]) every circle of radius past about
/// 21 m is drawn at the cap, and sags more than `δ`.
///
/// **What it substitutes, and why that is the lesser failure.** A
/// capped circle sags `r·(1 − cos(π/N))`, about `4.7e-6·r` — a
/// fraction of its own radius, whatever δ asked for. The other
/// failure is a count that grows as `√r` with nothing bounding it,
/// paid every frame the committed profiles are drawn and again by the
/// pick index built from them, which no triangle budget prices.
///
/// **The nominal case, and the two it does not cover.** The cap is
/// sized so the sag it permits is under a pixel on an 8K window at the
/// closest the camera dollies to a scene framed around the circle, at
/// the target's depth;
/// `a_capped_arc_sags_under_a_pixel_at_the_closest_seat` measures that
/// against the camera's own band and field of view, so a change to
/// either that spends the margin reds there. It does not hold when the
/// camera's scene radius was fitted before the arc was drawn (a fit is
/// owed only to the first body and to Zoom to fit, so a circle sketched
/// far larger than a framed body is seen from a band sized for the
/// body), nor for points of the arc nearer the eye than the target,
/// which are magnified toward the near plane. Both are
/// `work/vgeom/a-capped-arc-sags-past-a-pixel-from-a-stale-fit.md`.
const MAX_ARC_POINTS: usize = 1024;

/// **Whether a flattened point is a place**: both coordinates finite.
///
/// Asked of every coordinate [`flatten`] emits — the loop's own
/// vertices and an arc's interior points alike — because the drawn
/// output is what this module answers for, and a polyline carrying a
/// point that is not a pair of numbers is a picture of nowhere.
///
/// **Every is checkable**: the two `out.push` calls in [`flatten`] are
/// the only places a coordinate joins the output, so a reader holds
/// the whole population by grepping that function for `out.push`. The
/// arc frame goes through here too, one call further down, which is
/// the same question about a `[f64; 2]` and not a second one.
fn drawable(point: [f64; 2]) -> bool {
    point[0].is_finite() && point[1].is_finite()
}

/// The chords `curve` takes to sag less than `chord` ([`arc_points`]).
/// An ellipse arc is a unit circle's arc stretched, and a stretch
/// carries a chord to a chord and lengthens no sagitta past its
/// greater factor, so an ellipse arc is asked for at its greater
/// semi-axis.
fn chords_of(curve: Curved, chord: f64) -> Option<usize> {
    arc_points(curve.reach(), curve.sweep(), chord)
}

/// One loop, or an open path, as a polyline: every vertex, with each
/// arc segment subdivided finely enough that it sags less than `chord`.
///
/// `arcs` is each vertex's LEAVING segment ([`Drawn::arcs`]), the last
/// vertex's the closing one, or none at an open path's tip — `None` for
/// a line, the stored carrier and sweep for an arc — so this reads the
/// loop exactly as the kernel stores it, and every point along an arc is
/// the kernel's own evaluation of it
/// ([`Arc2::point_from`](pncad::geom_core::Arc2::point_from),
/// [`Ellipse2::point_from`](pncad::geom_core::Ellipse2::point_from), from
/// the segment's start vertex).
///
/// # Errors
///
/// The vertex ordinal at which a point stopped being one: the
/// vertex's own position, the arc frame of the segment leaving it, or
/// a point along that arc. **Refused rather than skipped**: a segment
/// dropped here would leave the loop drawn with a leg it does not
/// have, and a vertex dropped would put the legs either side of it
/// through a corner nobody authored — the same defect one door
/// along.
fn flatten(
    vertices: &[Point2<f64>],
    arcs: impl IntoIterator<Item = Option<Curved>>,
    chord: f64,
) -> Result<(Vec<[f64; 2]>, Vec<usize>), usize> {
    let mut out: Vec<[f64; 2]> = Vec::with_capacity(vertices.len());
    // Where each real vertex landed among the subdivisions. A caller
    // that wants to mark the loop's own points cannot recover this
    // afterwards — an arc's interior points are geometrically
    // indistinguishable from its ends — so the flattener, which is the
    // one place that knows, says it.
    let mut at: Vec<usize> = Vec::with_capacity(vertices.len());
    for (index, (&from, arc)) in vertices.iter().zip(arcs).enumerate() {
        // The loop's own vertex, asked the same question its arcs are
        // asked below and asked BEFORE it is emitted. A replay whose
        // literals are all finite can still land one past the top of
        // the exponent range, and every guard under this loop is about
        // an arc — so a loop with no arcs at all reaches none of them
        // and a polygon drawn through a point that is nowhere is
        // exactly what this module says it refuses.
        let place = from.to_array();
        if !drawable(place) {
            return Err(index);
        }
        at.push(out.len());
        out.push(place);
        let Some(arc) = arc else {
            continue;
        };
        // **Every point below is the arc evaluated from `from`**, a
        // rotation about `centre` by a fraction of `sweep`, so the
        // centre, radius and sweep are asked to be numbers before any
        // of them is used: a value that is not a number would otherwise
        // read as an ordinary arc all the way to the coordinates.
        //
        // **A frame of numbers does not make a point one**, so each
        // point is asked again as it is minted: a centre a few hundred
        // orders of magnitude from the origin and a radius to match sum
        // past the top of the range on the far side of the arc, with
        // every value here finite.
        let Some(count) = (chords_of(arc, chord)).filter(|_| drawable(arc.centre().to_array()))
        else {
            return Err(index);
        };
        for ordinal in 1..count {
            let p = arc.point_from(from, ordinal as f64 / count as f64);
            let place = p.to_array();
            if !drawable(place) {
                return Err(index);
            }
            out.push(place);
        }
    }
    Ok((out, at))
}

/// How many chords one arc of `radius` sweeping `theta` needs to sag
/// less than `chord`, or `None` when the three are not numbers to
/// answer from.
///
/// The sagitta of a sub-arc of angle φ is `r(1 - cos(φ/2))`, so the
/// admissible φ inverts that; a `chord` at or past the diameter asks
/// for no subdivision at all and gets the one-segment floor.
///
/// **The three guards below order their inputs, and the finite test is
/// what makes that an assumption they are allowed to make.** A `NaN`
/// takes NEITHER side of `chord <= 0.0`, of `ratio <= -1.0` or of
/// `step <= 0.0`, so every one of them used to fall through; the
/// arithmetic past them then answered `(NaN).ceil() as usize`, which
/// is `0`, which `clamp(1, MAX)` lifted to the one-segment floor. An
/// arc whose subdivision could not be computed was drawn as an arc
/// that needs one segment. An unbounded radius fell through in the
/// other direction and reached the cap, and its points are `±inf` or
/// `NaN` however many of them are drawn.
///
/// [`MAX_ARC_POINTS`] is still the answer for a request finer than the
/// cap can honour, and `1` for one coarse enough that the chord is the
/// arc; `None` is neither, which is the whole point of it being a third
/// answer rather than one of those two.
fn arc_points(radius: f64, theta: f64, chord: f64) -> Option<usize> {
    if !(radius.is_finite() && theta.is_finite() && chord.is_finite()) {
        return None;
    }
    if chord <= 0.0 || radius <= 0.0 {
        return Some(MAX_ARC_POINTS);
    }
    let ratio = 1.0 - chord / radius;
    if ratio <= -1.0 {
        return Some(1);
    }
    let step = 2.0 * pncad::geom_core::Real::acos(ratio.clamp(-1.0, 1.0));
    if step <= 0.0 {
        return Some(MAX_ARC_POINTS);
    }
    Some(((theta.abs() / step).ceil() as usize).clamp(1, MAX_ARC_POINTS))
}

/// **How big a tip mark in a profile preview is, in PIXELS** — the
/// cross-tick through a vertex; the heading arrow's tip sits this far
/// ahead of it, and a refused chain's cross spans it.
///
/// Screen-sized, because a tip mark
/// is an annotation on the chain and not a part of it: it has to read
/// at whatever zoom the chain is being looked at. A mark sized against
/// the model's extent is a fixed length in metres, so zooming in on a
/// small feature of a large profile blows the marks up across it, and
/// zooming out shrinks them below a pixel.
pub const TIP_MARK_PX: f64 = 20.0;

/// **Which way the chain leaves the vertex at `at`** — the separation
/// divided by its own length, or `None` where there is none to be had.
///
/// The next flattened point, which is the tangent to within the chord
/// tolerance the preview was flattened at. At the LAST vertex of an
/// open chain there is no leaving direction, so the INCOMING one is
/// answered instead: that tip is where the chain currently ends, and
/// the heading a reader wants there is the one it arrived on.
///
/// **A separation that is not a finite length has no direction
/// either**, which is the second thing the `None` arm says: two
/// flattened points far enough apart that a component of the
/// separation overflows, or a finite separation whose length does
/// (`(1.5e308, 1.5e308)`), or a poisoned point. A zero vector handed out
/// under the name of a unit one is this arm not being taken — the
/// caller would draw its tip mark along nothing and could not tell that
/// from a mark it drew.
///
/// Every other separation, subnormal ones included, answers its unit
/// direction to rounding ([`Vec2::direction_and_length`]'s prescale).
pub fn heading(points: &[[f64; 2]], at: usize, closed: bool) -> Option<[f64; 2]> {
    let (from, to) = if at + 1 < points.len() {
        (points[at], points[at + 1])
    } else if closed && points.len() > 1 {
        (points[at], points[0])
    } else if at > 0 {
        (points[at - 1], points[at])
    } else {
        return None;
    };
    let (direction, length) = Vec2::new(to[0] - from[0], to[1] - from[1]).direction_and_length();
    (length.is_finite() && length > 0.0).then_some([direction.x, direction.y])
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use crate::props::Notation;
    use pncad::document::{EvalError, SlotId};
    use pncad::geom_core::{Point2, Tol};
    use pncad::profile::{
        ArcData, ArcSide, DirectedTarget, Direction, PathErrorKind, ProfileError, SketchPlane,
        Step, Target, TipState, Verb,
    };

    use super::{LoopEnd, PreviewError, PreviewHold, PreviewLoop, ProfilePreview, arc_points};
    use crate::frame::Tone;
    use crate::test_support::{self, line_to, two_legs};

    /// **Every leg the preview draws is mapped to a step**
    /// ([`super::leg_steps`]), over thirteen loop kinds: the fillet
    /// family, the far end, the seam close and the whole-loop carriers.
    /// Each loop's owners and where its vertex 0 sits beside its
    /// `start` point are printed, for a reader checking the numbers by eye.
    #[test]
    fn leg_steps_map_every_drawn_leg_of_every_kind() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let tol = Tol::witness();
        let p = |x: f64, y: f64| Point2::new(x * 0.01, y * 0.01);
        let lt = |x: f64, y: f64| Step::LineTo(Target::Point(p(x, y)));
        let fillet = |r: f64| Step::Fillet { radius: r * 0.01 };
        let up = Step::Toward { dx: 0.0, dy: 1.0 };
        let east = Step::Toward { dx: 1.0, dy: 0.0 };
        let mut rounded = crate::test_support::filleted_sides(
            0.004,
            &[
                (0.01, 0.0, 0.0),
                (0.02, 0.01, FRAC_PI_2),
                (0.01, 0.02, PI),
                (0.0, 0.01, -FRAC_PI_2),
            ],
        );
        rounded.push(Step::CloseTo);
        let cases: Vec<(&str, Vec<Step<f64>>)> = vec![
            ("rounded square, seam close", rounded),
            (
                "far end",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    east,
                    fillet(0.5),
                    up,
                    Step::FarEndTo(p(2.0, 2.0)),
                    lt(0.0, 2.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "far end, exact fit",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    east,
                    fillet(2.0),
                    up,
                    Step::FarEndTo(p(2.0, 2.0)),
                    lt(0.0, 2.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "rides on",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::Angle(0.0),
                    fillet(1.0),
                    Step::At(p(10.0, 10.0)),
                    Step::Angle(FRAC_PI_2),
                    Step::Line(0.03),
                    lt(0.0, 13.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "line_to arrival",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::Angle(0.0),
                    fillet(1.0),
                    Step::At(p(10.0, 5.0)),
                    lt(10.0, 10.0),
                    lt(0.0, 10.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "two fillets",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::Angle(0.0),
                    fillet(1.0),
                    Step::At(p(10.0, 5.0)),
                    Step::Angle(FRAC_PI_2),
                    fillet(1.0),
                    Step::At(p(0.0, 10.0)),
                    Step::Angle(PI),
                    Step::Line(0.01),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "fused arrival, exact fit",
                vec![
                    Step::Start(p(0.0, 2.0)),
                    lt(0.0, 0.0),
                    Step::Toward { dx: 2.0, dy: 0.0 },
                    Step::FilletArc {
                        radius: 0.01,
                        spec: ArcData::Center {
                            c: p(0.0, 0.0),
                            winding: pncad::profile::ArcSweep::Ccw,
                            target: Target::Start,
                        },
                    },
                ],
            ),
            (
                "arc leg, fillet",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::ArcTo(ArcData::Bulge {
                        target: Target::Point(p(10.0, 0.0)),
                        b: 0.2,
                    }),
                    Step::Tangent,
                    fillet(1.0),
                    up,
                    Step::FarEndTo(p(12.0, 10.0)),
                    lt(0.0, 10.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "seam",
                vec![
                    Step::Start(p(4.0, 0.0)),
                    lt(10.0, 0.0),
                    lt(10.0, 10.0),
                    lt(5.0, 5.0),
                    Step::Tangent,
                    fillet(1.0),
                    Step::CloseTo,
                ],
            ),
            (
                "continue",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    lt(10.0, 0.0),
                    Step::Tangent,
                    Step::LineTo(Target::Point(p(20.0, 0.0))),
                    lt(20.0, 10.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "fused entry",
                test_support::fused_entry_then(Step::LineTo(Target::Start)),
            ),
            (
                "circle split",
                vec![Step::CircleSplit {
                    centre: p(0.0, 0.0),
                    radius: 0.01,
                    n: 5,
                    phase: 0.3,
                }],
            ),
            (
                "ellipse",
                vec![Step::Ellipse {
                    centre: p(0.0, 0.0),
                    along: pncad::geom_core::Vec2::new(3.0, 4.0),
                    a: 0.02,
                    b: 0.01,
                }],
            ),
            (
                "rectangle",
                vec![Step::Rectangle {
                    centre: p(0.0, 0.0),
                    width: 0.02,
                    height: 0.01,
                }],
            ),
        ];
        let mut bad = Vec::new();
        for (name, steps) in cases {
            let drawn = previewed(vec![steps.clone()]);
            let legs = super::leg_steps(std::slice::from_ref(&steps), tol);
            match (&drawn, &legs[0]) {
                (Ok(d), Some(owners)) => {
                    let lp = &d.loops[0];
                    let verbs: Vec<String> = owners
                        .iter()
                        .map(|&s| format!("{s}:{:?}", steps[s].verb()))
                        .collect();
                    let first = steps.first().and_then(|s| match s {
                        Step::Start(at) => Some([at.x, at.y]),
                        _ => None,
                    });
                    println!(
                        "{name}: end {:?}, owners {verbs:?}; vertex 0 at {:?}, the `at` at {first:?}",
                        lp.end.closes(),
                        lp.points[0]
                    );
                }
                (Ok(_), None) => bad.push(format!("{name}: drawn but unmapped")),
                (Err(e), _) => bad.push(format!("{name}: preview refused {e}")),
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// every step's number is at its own
    /// point. For each kind: a step that draws legs is numbered at the
    /// end of its last leg; an `at` that draws none at the point it
    /// binds; each step at most once; and no point carries more than
    /// three numbers. Prints the labels for the report.
    #[test]
    fn step_points_of_every_kind() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let tol = Tol::witness();
        let p = |x: f64, y: f64| Point2::new(x * 0.01, y * 0.01);
        let lt = |x: f64, y: f64| Step::LineTo(Target::Point(p(x, y)));
        let fillet = |r: f64| Step::Fillet { radius: r * 0.01 };
        let up = Step::Toward { dx: 0.0, dy: 1.0 };
        let east = Step::Toward { dx: 1.0, dy: 0.0 };
        let mut rounded = crate::test_support::filleted_sides(
            0.004,
            &[
                (0.01, 0.0, 0.0),
                (0.02, 0.01, FRAC_PI_2),
                (0.01, 0.02, PI),
                (0.0, 0.01, -FRAC_PI_2),
            ],
        );
        rounded.push(Step::CloseTo);
        let cases: Vec<(&str, Vec<Step<f64>>)> = vec![
            ("rounded square, seam close", rounded),
            (
                "far end",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    east,
                    fillet(0.5),
                    up,
                    Step::FarEndTo(p(2.0, 2.0)),
                    lt(0.0, 2.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "far end, exact fit",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    east,
                    fillet(2.0),
                    up,
                    Step::FarEndTo(p(2.0, 2.0)),
                    lt(0.0, 2.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "rides on",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::Angle(0.0),
                    fillet(1.0),
                    Step::At(p(10.0, 10.0)),
                    Step::Angle(FRAC_PI_2),
                    Step::Line(0.03),
                    lt(0.0, 13.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "line_to arrival",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::Angle(0.0),
                    fillet(1.0),
                    Step::At(p(10.0, 5.0)),
                    lt(10.0, 10.0),
                    lt(0.0, 10.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "two fillets",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::Angle(0.0),
                    fillet(1.0),
                    Step::At(p(10.0, 5.0)),
                    Step::Angle(FRAC_PI_2),
                    fillet(1.0),
                    Step::At(p(0.0, 10.0)),
                    Step::Angle(PI),
                    Step::Line(0.01),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "fused arrival, exact fit",
                vec![
                    Step::Start(p(0.0, 2.0)),
                    lt(0.0, 0.0),
                    Step::Toward { dx: 2.0, dy: 0.0 },
                    Step::FilletArc {
                        radius: 0.01,
                        spec: ArcData::Center {
                            c: p(0.0, 0.0),
                            winding: pncad::profile::ArcSweep::Ccw,
                            target: Target::Start,
                        },
                    },
                ],
            ),
            (
                "arc leg, fillet",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    Step::ArcTo(ArcData::Bulge {
                        target: Target::Point(p(10.0, 0.0)),
                        b: 0.2,
                    }),
                    Step::Tangent,
                    fillet(1.0),
                    up,
                    Step::FarEndTo(p(12.0, 10.0)),
                    lt(0.0, 10.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "seam",
                vec![
                    Step::Start(p(4.0, 0.0)),
                    lt(10.0, 0.0),
                    lt(10.0, 10.0),
                    lt(5.0, 5.0),
                    Step::Tangent,
                    fillet(1.0),
                    Step::CloseTo,
                ],
            ),
            (
                "continue",
                vec![
                    Step::Start(p(0.0, 0.0)),
                    lt(10.0, 0.0),
                    Step::Tangent,
                    Step::LineTo(Target::Point(p(20.0, 0.0))),
                    lt(20.0, 10.0),
                    Step::LineTo(Target::Start),
                ],
            ),
            (
                "fused entry",
                test_support::fused_entry_then(Step::LineTo(Target::Start)),
            ),
            (
                "circle split",
                vec![Step::CircleSplit {
                    centre: p(0.0, 0.0),
                    radius: 0.01,
                    n: 5,
                    phase: 0.3,
                }],
            ),
            (
                "ellipse",
                vec![Step::Ellipse {
                    centre: p(0.0, 0.0),
                    along: pncad::geom_core::Vec2::new(3.0, 4.0),
                    a: 0.02,
                    b: 0.01,
                }],
            ),
            (
                "rectangle",
                vec![Step::Rectangle {
                    centre: p(0.0, 0.0),
                    width: 0.02,
                    height: 0.01,
                }],
            ),
        ];
        let mut cases = cases;
        cases.push((
            "circle",
            vec![Step::Circle {
                centre: p(0.0, 0.0),
                radius: 0.01,
            }],
        ));
        cases.push((
            "unfinished square",
            vec![
                Step::Start(p(0.0, 0.0)),
                lt(1.0, 0.0),
                lt(1.0, 1.0),
                lt(0.0, 1.0),
            ],
        ));
        cases.push((
            "unfinished, trailing fillet",
            vec![
                Step::Start(p(0.0, 0.0)),
                lt(1.0, 0.0),
                lt(1.0, 1.0),
                Step::Tangent,
                fillet(0.2),
            ],
        ));
        let mut bad = Vec::new();
        for (name, steps) in cases {
            let Ok(drawn) = previewed(vec![steps.clone()]) else {
                bad.push(format!("{name}: does not draw"));
                continue;
            };
            let legs = super::leg_steps(std::slice::from_ref(&steps), tol);
            let Some(owners) = legs[0].as_deref() else {
                bad.push(format!("{name}: unmapped"));
                continue;
            };
            let lp = &drawn.loops[0];
            let points = super::step_points(&steps, lp);
            let mut labels: Vec<([f64; 2], Vec<usize>)> = Vec::new();
            for &(step, at) in &points {
                match labels.iter_mut().find(|(place, _)| {
                    ((place[0] - at[0]).powi(2) + (place[1] - at[1]).powi(2)).sqrt() < 1e-6
                }) {
                    Some((_, said)) => said.push(step),
                    None => labels.push((at, vec![step])),
                }
            }
            println!("{name}: owners {owners:?}; labels {labels:?}");
            for (step, at) in &points {
                if points.iter().filter(|(s, _)| s == step).count() != 1 {
                    bad.push(format!("{name}: step {step} numbered twice"));
                }
                if let Some(leg) = owners.iter().rposition(|o| o == step) {
                    let end = *super::leg_points(lp, leg).last().expect("a leg has points");
                    if end != *at {
                        bad.push(format!(
                            "{name}: step {step} at {at:?}, its last leg ends at {end:?}"
                        ));
                    }
                } else if let Step::Start(bound) | Step::At(bound) = steps[*step]
                    && [bound.x, bound.y] != *at
                {
                    bad.push(format!("{name}: `at` {step} at {at:?}, binds {bound:?}"));
                }
            }
            for (at, said) in &labels {
                if said.len() >= 3 {
                    println!(
                        "{name}: {} numbers on one point {at:?}: {said:?}",
                        said.len()
                    );
                }
                if said.len() > 3 {
                    bad.push(format!("{name}: {said:?} pile on {at:?}"));
                }
            }
            let unnumbered: Vec<usize> = (0..steps.len())
                .filter(|s| !points.iter().any(|(each, _)| each == s))
                .collect();
            if !unnumbered.is_empty() {
                println!("{name}: unnumbered {unnumbered:?}");
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// **Each drawn leg is the step that drew it** ([`super::leg_steps`]):
    /// a closed square's four legs are steps 1 to 4 (step 0 is its `at`,
    /// which draws none); the same chain left open draws only its
    /// authored legs, steps 1 and 2; a circle's two halves are both its
    /// one step; and a point on an arc's flattening is on the arc's
    /// step ([`super::step_of_segment`]), not on the next leg's.
    #[test]
    fn each_drawn_leg_is_the_step_that_drew_it() {
        let tol = Tol::witness();
        let open = test_support::two_legs(0.0, 0.0);
        let circle = Step::Circle {
            centre: Point2::new(0.0, 0.0),
            radius: 0.01,
        };
        let arc = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Point(Point2::new(0.02, 0.0)),
                b: 0.5,
            }),
            Step::LineTo(Target::Start),
        ];
        let loops = vec![test_support::square_path(), open, vec![circle], arc.clone()];
        let legs = super::leg_steps(&loops, tol);
        assert_eq!(
            legs,
            vec![
                Some(vec![1, 2, 3, 4]),
                Some(vec![1, 2]),
                Some(vec![0, 0]),
                Some(vec![1, 2]),
            ],
        );
        let drawn = previewed(vec![arc]).expect("the arc and its chord draw");
        let lp = &drawn.loops[0];
        assert!(lp.legs.is_some(), "the arc loop is mapped");
        assert!(
            lp.vertices[1] > 1,
            "the arc is flattened into several segments"
        );
        for segment in 0..lp.vertices[1] {
            assert_eq!(super::step_of_segment(lp, segment), Some(1), "{segment}");
        }
        assert_eq!(super::step_of_segment(lp, lp.vertices[1]), Some(2));
    }

    /// **Every verb has its own phrase, and it is neither the method
    /// name nor the variant identifier** — over every verb it offers, so a verb
    /// the table gains arrives checked (the match itself makes it
    /// compile only with a phrase). Two verbs sharing a phrase would
    /// make the menu and a refusal ambiguous about which step they
    /// name; a phrase equal to the method name is the code the editor
    /// stopped showing. `circle` and `rectangle` are words a person
    /// says too, so only a phrase that SPELLS a method (an underscore,
    /// or the bare `at`/`to`) is held against.
    #[test]
    fn every_verb_has_its_own_phrase_and_none_is_code() {
        let mut said: Vec<(&str, Verb)> = Vec::new();
        for &verb in Verb::ALL.iter() {
            let phrase = verb.phrase();
            assert_ne!(phrase, format!("{verb:?}"), "{verb:?} says its identifier");
            let method = verb.to_string();
            assert!(
                !(phrase == method && (method.contains('_') || method.len() <= 2)),
                "{verb:?} says its method name {method:?}"
            );
            assert!(
                !phrase.contains('_'),
                "{verb:?} says {phrase:?}, which is code"
            );
            if let Some((_, other)) = said.iter().find(|(each, _)| *each == phrase) {
                panic!("{verb:?} and {other:?} both say {phrase:?}");
            }
            said.push((phrase, verb));
        }
    }

    /// **A placed step's numbers are ones a person would type**: a leg
    /// picked off the end of a bulged arc reads in whole tenths of a
    /// millimetre, where the arc's own end heading leaves its arithmetic
    /// in the last digits. Red where the geometry's numbers are written
    /// as they come.
    #[test]
    fn a_placed_steps_numbers_carry_no_noise() {
        let tol = Tol::witness();
        let steps = [
            Step::Start(Point2::new(0.0, 0.0)),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Point(Point2::new(0.01, 0.0)),
                b: 0.5,
            }),
        ];
        for notation in [Notation::CANONICAL, Notation::DEFAULT] {
            let step = super::placed_step(
                (Verb::LineTo, None, super::ReadAs::Loops),
                None,
                (&steps, &[]),
                None,
                notation,
                tol,
            );
            let Step::LineTo(Target::Point(at)) = step else {
                panic!("a line_to to a point: {step:?}")
            };
            for metres in [at.x, at.y] {
                let said = crate::props::shown_in(Some(notation.length.def()), metres).to_string();
                assert!(said.len() <= 7, "{said} in {:?}", notation.length);
            }
        }
    }

    /// **Legs picked one after another at a chain's open end draw a
    /// square**: off a lone `at` on the origin the first runs along `+x`
    /// for [`super::NOTHING_DRAWN`], each after it turns a quarter left
    /// off the leg before and runs as long, and the fourth, landing on
    /// the start, closes on it: the loop previews whole and valid.
    #[test]
    fn line_to_rows_picked_at_the_open_end_draw_a_square() {
        let tol = Tol::witness();
        let mut steps = vec![super::placed_step(
            (Verb::Start, None, super::ReadAs::Loops),
            None,
            (&[], &[]),
            None,
            Notation::CANONICAL,
            tol,
        )];
        let s = super::NOTHING_DRAWN;
        for want in [[s, 0.0], [s, s], [0.0, s]] {
            let step = super::placed_step(
                (Verb::LineTo, None, super::ReadAs::Loops),
                None,
                (&steps, &[]),
                None,
                Notation::CANONICAL,
                tol,
            );
            let Step::LineTo(Target::Point(at)) = step else {
                panic!("a line_to to a point: {step:?}")
            };
            assert!(
                (at.x - want[0]).abs() < 1e-12 && (at.y - want[1]).abs() < 1e-12,
                "after {} steps the leg runs to {want:?}, not ({}, {})",
                steps.len(),
                at.x,
                at.y
            );
            steps.push(step);
        }
        let last = super::placed_step(
            (Verb::LineTo, None, super::ReadAs::Loops),
            None,
            (&steps, &[]),
            None,
            Notation::CANONICAL,
            tol,
        );
        assert!(
            matches!(last, Step::LineTo(Target::Start)),
            "the fourth closes on the start: {last:?}"
        );
        steps.push(last);
        let drawn = super::preview(super::profile_plane(), &[steps], tol, 1.0e-4)
            .expect("the square previews");
        assert!(
            drawn.hold().is_none(),
            "whole and valid: {:?}",
            drawn.hold().map(|h| h.to_string())
        );
    }

    /// **A `line to` picked at the open end of a chain draws after a
    /// direction**, wherever that points: a side that leaves an arc
    /// smoothly, off the arc's level end and off a slanted one, and a leg
    /// along a written angle.
    #[test]
    fn a_line_to_picked_at_an_open_end_after_a_direction_draws() {
        let tol = Tol::witness();
        let arc = |to: (f64, f64)| {
            vec![
                Step::Start(Point2::new(0.0, 0.0)),
                line_to(0.03, 0.0),
                Step::Tangent,
                Step::ArcTo(ArcData::End {
                    target: Target::Point(Point2::new(to.0, to.1)),
                }),
                Step::Tangent,
            ]
        };
        for mut steps in [
            arc((0.03, 0.015)),
            arc((0.04, 0.007)),
            vec![Step::Start(Point2::new(0.0, 0.0)), Step::Angle(0.7)],
        ] {
            let at = steps.len();
            let state = super::tip_state_at(&steps, at, tol);
            for (read, notation) in [
                (super::ReadAs::Loops, Notation::CANONICAL),
                (super::ReadAs::Loops, Notation::DEFAULT),
                (super::ReadAs::Path, Notation::CANONICAL),
                (super::ReadAs::Path, Notation::DEFAULT),
            ] {
                steps.truncate(at);
                steps.push(super::placed_step(
                    (Verb::LineTo, state, read),
                    None,
                    (&steps, &[]),
                    None,
                    notation,
                    tol,
                ));
                assert_eq!(
                    super::tip_state_at(&steps, at + 1, tol),
                    Some(TipState::DirectedPoint),
                    "{read:?}: {steps:?}"
                );
            }
        }
    }

    /// **A `line to` put in mid-chain after a direction stays on its
    /// ray**, read as loops and as a path, and the loop around it still
    /// draws whole: after a joint declared tangent, and after a written
    /// angle. With no direction before it, it is bent off the leg it
    /// splits (the last row).
    #[test]
    fn a_line_to_put_in_after_a_direction_stays_on_its_ray() {
        let tol = Tol::witness();
        let start = Step::Start(Point2::new(0.0, 0.0));
        let home = Step::LineTo(Target::Start);
        let smooth = [start, line_to(0.01, 0.0), Step::Tangent];
        let angled = [start, Step::Angle(0.0)];
        let bare = [start, line_to(0.01, 0.0)];
        let corner = [line_to(0.03, 0.03), home];
        type Row<'a> = (&'a [Step<f64>], &'a [Step<f64>], bool);
        let rows: [Row<'_>; 3] = [
            (&smooth, &corner, true),
            (&angled, &corner, true),
            (&bare, &corner, false),
        ];
        for (before, after, on_the_ray) in rows {
            let state = super::tip_state_at(before, before.len(), tol);
            for read in [super::ReadAs::Loops, super::ReadAs::Path] {
                let step = super::placed_step(
                    (Verb::LineTo, state, read),
                    None,
                    (before, after),
                    None,
                    Notation::DEFAULT,
                    tol,
                );
                let Step::LineTo(Target::Point(to)) = step else {
                    panic!("{read:?}, a line to a point: {step:?}")
                };
                assert_eq!(to.y == 0.0, on_the_ray, "{read:?}, {before:?}: {step:?}");
                let whole = [before, &[step], after].concat();
                assert!(super::stands_clean(&whole, tol), "{read:?}: {whole:?}");
            }
        }
    }

    /// **A step whose verb is changed keeps every number both verbs
    /// have**, whatever is drawn around it: a whole loop's centre and
    /// radius, a leg's end, an arc's centre, a corner's radius.
    ///
    /// Red where the new verb's step is placed as if its row were empty,
    /// where a leg's end is dropped for an arc form that writes none, and
    /// where `fillet corner onto arc`, whose leg is written at the
    /// arrival's roles, is read at the first's.
    #[test]
    fn a_changed_verb_keeps_the_numbers_both_verbs_have() {
        let tol = Tol::witness();
        let p = |x, y| Target::Point(Point2::new(x, y));
        let end = p(0.0, 0.015);
        let centre = Point2::new(0.003, -0.002);
        let bend = |target| ArcData::Center {
            c: Point2::new(0.004, 0.009),
            winding: pncad::profile::ArcSweep::Cw,
            target,
        };
        let circle = Step::Circle {
            centre,
            radius: 0.005,
        };
        let chain = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.013, 0.0)];
        // A verb that takes a bearing is picked where the tip has one.
        let headed = [chain[0], chain[1], Step::Tangent];
        let at = |verb| -> &[Step<f64>] {
            match verb {
                Verb::Fillet | Verb::FilletArc => &headed,
                _ => &chain,
            }
        };
        let picked = |was: Step<f64>, verb, before: &[Step<f64>]| {
            let state = super::tip_state_at(before, before.len(), tol);
            assert!(super::admits_at(state, verb).is_ok(), "{verb} at {state:?}");
            super::placed_step(
                (verb, state, super::ReadAs::Loops),
                Some(super::Was::plain(&was)),
                (before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            )
        };
        let split = picked(circle, Verb::CircleSplit, &[]);
        assert!(
            matches!(split, Step::CircleSplit { centre: c, radius, .. }
                if c.equals_exactly(centre) && radius == 0.005),
            "{split:?}"
        );
        let whole = picked(circle, Verb::Rectangle, &[]);
        assert!(
            matches!(whole, Step::Rectangle { centre: c, .. } if c.equals_exactly(centre)),
            "{whole:?}"
        );
        let oval = picked(circle, Verb::Ellipse, &[]);
        assert!(
            matches!(oval, Step::Ellipse { centre: c, a, b, .. }
                if c.equals_exactly(centre) && a > b && b > 0.0),
            "{oval:?}"
        );
        let ends = |step: &Step<f64>| super::legs(step).map(|leg| leg.and_then(super::Leg::end));
        for (was, verb) in [
            (Step::LineTo(end), Verb::ArcTo),
            (Step::LineTo(end), Verb::ArcFillet),
            (Step::LineTo(end), Verb::FilletArc),
            (Step::LineTo(Target::Start), Verb::ArcTo),
            (Step::ArcTo(bend(end)), Verb::LineTo),
            (Step::ArcTo(bend(end)), Verb::FilletArc),
        ] {
            let now = picked(was, verb, at(verb));
            assert_eq!(now.verb(), verb);
            assert_eq!(
                format!("{:?}", ends(&now)),
                format!("{:?}", ends(&was)),
                "{was:?} as {now:?}"
            );
        }
        let onto = picked(Step::ArcTo(bend(end)), Verb::FilletArc, &headed);
        assert!(
            matches!(onto, Step::FilletArc { spec: ArcData::Center { c, .. }, .. }
                if c.equals_exactly(Point2::new(0.004, 0.009))),
            "{onto:?}"
        );
        let filleted = picked(Step::Fillet { radius: 0.0007 }, Verb::FilletArc, &headed);
        assert!(
            matches!(filleted, Step::FilletArc { radius, .. } if radius == 0.0007),
            "{filleted:?}"
        );
        // A circle's radius is not a corner's.
        let corner = picked(circle, Verb::Fillet, &headed);
        assert!(
            matches!(corner, Step::Fillet { radius } if radius != 0.005),
            "{corner:?}"
        );
        // The end that is kept is where the step ended; the leg that
        // opened it is what a verb whose leg opens the step has of it.
        let both = Step::ArcFilletArc {
            spec: bend(p(0.02, 0.01)),
            radius: 0.0007,
            spec2: bend(end),
        };
        let said = |step: &Step<f64>| format!("{:?}", ends(step));
        for (verb, kept) in [
            (Verb::LineTo, end),
            (Verb::ArcTo, end),
            (Verb::FilletArc, end),
            (Verb::ArcFillet, p(0.02, 0.01)),
        ] {
            let now = picked(both, verb, at(verb));
            assert_eq!(said(&now), format!("{:?}", [Some(kept), None]), "{now:?}");
        }
        let now = picked(Step::LineTo(end), Verb::ArcFilletArc, &chain);
        assert_eq!(format!("{:?}", ends(&now)[1]), format!("{:?}", Some(end)));
        // An arc switched to another mode keeps its end, by the same rule.
        let was = Step::ArcTo(bend(end));
        let now = Step::ArcTo(super::fresh_arc(pncad::profile::ArcMode::Via));
        let moded = super::replaced(
            super::Was::plain(&was),
            (&now, super::ReadAs::Loops),
            (&chain, &[]),
            None,
            Notation::DEFAULT,
            tol,
        )
        .expect("the form moved");
        assert_eq!(format!("{:?}", ends(&moded)), format!("{:?}", ends(&was)));
    }

    /// **The last leg is the last one drawn**, whatever has been declared or
    /// bound since: a step that leaves the pen where it was draws none.
    ///
    /// Red where the step before the row is taken for the leg's.
    #[test]
    fn a_declaration_after_a_leg_keeps_the_legs_length() {
        let tol = Tol::witness();
        let chain = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.03, 0.0),
            line_to(0.03, 0.002),
        ];
        let afters = [
            &[][..],
            &[Step::Tangent],
            &[Step::Turn(1.0)],
            &[Step::Toward { dx: 1.0, dy: 1.0 }],
        ];
        for after in afters {
            let site = super::Site::of(&[&chain[..], after].concat(), &[], None, tol);
            assert_eq!(site.last_leg, Some(0.002), "{after:?}");
            assert_eq!(site.last_straight, Some(0.002), "{after:?}");
        }
    }

    /// **A fresh arc's end is placed off what is drawn**, in every mode
    /// that writes one: it does not stand at the numbers the form starts
    /// from.
    #[test]
    fn a_fresh_arcs_end_is_placed_whatever_its_mode() {
        let tol = Tol::witness();
        let corner = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.013, 0.0)];
        let headed = [corner[0], corner[1], Step::Toward { dx: 1.0, dy: 1.0 }];
        for &mode in pncad::profile::ArcMode::ALL {
            let fresh = super::fresh_arc(mode);
            let Some(start) = fresh.target() else {
                continue;
            };
            let before: &[Step<f64>] = if mode == pncad::profile::ArcMode::End {
                &headed
            } else {
                &corner
            };
            let placed = super::placed(
                (Step::ArcTo(fresh), super::ReadAs::Loops),
                None,
                (before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            );
            let Step::ArcTo(arc) = placed else {
                panic!("an arc stays an arc");
            };
            let end = arc.target().expect("the mode writes an end");
            assert_ne!(format!("{end:?}"), format!("{start:?}"), "{mode:?}");
        }
    }

    /// **A held arc onto a trace says which crossing it runs to**, in
    /// every mode that writes an end.
    #[test]
    fn a_held_arc_says_the_trace_its_end_reads() {
        use pncad::document::{
            Doc, LoopProgram, ProgramArcData, ProgramStep, ProgramTarget, TraceCrossing,
            TracePassage,
        };
        let doc = Doc::empty_derived("a held arc's words", Tol::witness());
        for &mode in pncad::profile::ArcMode::ALL {
            let fresh = super::fresh_arc(mode);
            let LoopProgram::Chain(mut steps) =
                LoopProgram::from_recorded(&[Step::ArcTo(fresh)]).expect("finite numbers")
            else {
                panic!("an arc is a chain's step");
            };
            let [ProgramStep::ArcTo(spec)] = steps.as_mut_slice() else {
                panic!("one arc");
            };
            let written = match spec {
                ProgramArcData::Bulge { target, .. }
                | ProgramArcData::Via { target, .. }
                | ProgramArcData::Center { target, .. }
                | ProgramArcData::End { target } => {
                    *target = ProgramTarget::OnTrace {
                        face: 3,
                        crossing: TraceCrossing::first(TracePassage::Leave),
                    };
                    true
                }
                ProgramArcData::Radius { .. }
                | ProgramArcData::Sweep { .. }
                | ProgramArcData::ArcLen { .. } => false,
            };
            let said = super::HeldStep(LoopProgram::Chain(steps).into()).words(
                &doc,
                &[],
                Notation::CANONICAL,
            );
            assert_eq!(said.contains("traced face 3"), written, "{mode:?}: {said}");
        }
    }

    /// **Every verb the lattice admits at a row is placed so the loop
    /// gains no refusal**, at an empty loop's entry, after a lone `at`,
    /// at a chain's open end, between two legs of a closed square, and
    /// before a turn that draws no leg — except where the step after
    /// the row has no row at the tip the verb leaves (a fillet's open
    /// arrival before a leg: the verb, not a number, is refused), and
    /// the cases listed, whose geometry no placing gives
    /// ([`super::placed`]'s doc).
    #[test]
    fn every_admitted_verb_is_placed_without_a_new_refusal() {
        use super::Standing;
        let tol = Tol::witness();
        let square = test_support::square_path();
        let turned = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.01, 0.0),
            Step::Turn(core::f64::consts::FRAC_PI_2),
            Step::Line(0.01),
            Step::LineTo(Target::Start),
        ];
        let declared = [&square[..3], &[Step::Tangent]].concat();
        type Site<'a> = (&'a str, &'a [Step<f64>], &'a [Step<f64>]);
        let sites: [Site<'_>; 6] = [
            ("an empty loop", &[], &[]),
            ("after a lone at", &square[..1], &[]),
            ("an open end", &square[..3], &[]),
            ("after a declared joint", &declared, &[]),
            ("between legs", &square[..2], &square[2..]),
            ("before a turn", &turned[..2], &turned[2..]),
        ];
        // A joint declared at a square corner is not the joint there,
        // whatever the numbers; the compound fillets' arcs are placed
        // at one mode's numbers, which the corner beside them leaves
        // no room for. A half ellipse before a turn is left across its
        // own chord, so the line after the turn runs back through it.
        let known = |site: &str, verb: Verb| {
            matches!(
                (site, verb),
                ("between legs" | "before a turn", Verb::Tangent | Verb::Cusp)
                    | ("before a turn", Verb::EllipseTo)
                    | (_, Verb::FilletArc | Verb::ArcFilletArc)
            )
        };
        let mut refused = Vec::new();
        for (name, before, after) in sites {
            let state = super::tip_state_at(before, before.len(), tol);
            let whole: Vec<Step<f64>> = before.iter().chain(after).copied().collect();
            let without = Standing::of(&whole, tol, 1.0e-4);
            for &verb in Verb::ALL.iter() {
                if super::admits_at(state, verb).is_err() || known(name, verb) {
                    continue;
                }
                let step = super::placed_step(
                    (verb, state, super::ReadAs::Loops),
                    None,
                    (before, after),
                    None,
                    Notation::CANONICAL,
                    tol,
                );
                let with: Vec<Step<f64>> = before
                    .iter()
                    .copied()
                    .chain([step])
                    .chain(after.iter().copied())
                    .collect();
                let typed = after.first().is_none_or(|next| {
                    let left = super::tip_state_at(&with, before.len() + 1, tol);
                    super::admits_at(left, next.verb()).is_ok()
                });
                let standing = Standing::of(&with, tol, 1.0e-4);
                if typed && standing != Standing::Clean && standing > without {
                    refused.push(format!("{name}: {verb} as {step:?} ({standing:?})"));
                }
            }
        }
        assert!(
            refused.is_empty(),
            "placed with a new refusal:\n{}",
            refused.join("\n")
        );
    }

    /// **A fillet's sides are placed where the step builds, in every form**:
    /// at an open end that heads somewhere, each side it can leave onto each
    /// it can arrive on; and a row switched from one form to another is
    /// placed again in the form it was switched to.
    #[test]
    fn every_form_of_a_fillet_is_placed_where_it_builds() {
        use super::{ArcMode, FilletFrom, ReadAs, Rounding, Standing, TargetKind, ToForm};
        use pncad::profile::ArcSweep;
        let tol = Tol::witness();
        let square = test_support::square_path();
        let before = [&square[..3], &[Step::Tangent]].concat();
        let state = super::tip_state_at(&before, before.len(), tol).expect("the tip is known");
        let form = |step: &Step<f64>| match step {
            Step::FilletOne(fillet) => (
                matches!(fillet.from(), FilletFrom::Ahead),
                core::mem::discriminant(&ToForm::from(&fillet.to())),
            ),
            other => panic!("{other:?}"),
        };
        let at = (Verb::FilletOne, Some(state), ReadAs::Loops);
        let around: (&[Step<f64>], &[Step<f64>]) = (&before, &[]);
        let picked = super::placed_step(at, None, around, None, Notation::CANONICAL, tol);
        let Step::FilletOne(fillet) = picked else {
            panic!("{picked:?}");
        };
        let forms = super::arc_specs_at(Verb::FilletOne, state)[0];
        let arcs = (ArcMode::ALL.iter())
            .filter(|&&mode| forms.admits_mode(mode))
            .map(|&mode| FilletFrom::Arc(super::fresh_arc_in(mode, forms)));
        let (mut refused, mut tried) = (Vec::new(), 0);
        for from in core::iter::once(FilletFrom::Ahead).chain(arcs) {
            for to in [
                ToForm::Along,
                ToForm::EndsAt(TargetKind::Point),
                ToForm::Center(ArcSweep::Ccw, TargetKind::Point),
                ToForm::Radius(ArcSide::Left),
                ToForm::Via(TargetKind::Point),
            ] {
                let to = super::fresh_fillet_to(to);
                let now = Rounding::between(from, fillet.radius(), ArcSide::Left, to);
                let now = Step::FilletOne(now);
                let was = super::Was::plain(&picked);
                let now_at = (&now, ReadAs::Loops);
                let Some(step) =
                    super::replaced(was, now_at, around, None, Notation::CANONICAL, tol)
                else {
                    assert_eq!(form(&now), form(&picked));
                    continue;
                };
                tried += 1;
                assert_eq!(form(&step), form(&now));
                let steps = [&before[..], &[step]].concat();
                let standing = Standing::of(&steps, tol, 1.0e-4);
                if standing != Standing::Clean {
                    refused.push(format!("{step:?} ({standing:?})"));
                }
            }
        }
        assert!(tried > 30, "{tried}");
        assert!(refused.is_empty(), "{}", refused.join("\n"));
    }

    /// **An arc switched to a mode that fixes its own departure leaves
    /// along the direction bound before it**, whichever way it turned and
    /// wherever its end is moved, so the switch refuses nothing; and where
    /// its end is new, it turns as it did. At an open end, of a path's
    /// chain as of a loop's.
    #[test]
    fn an_arc_off_a_bound_direction_is_placed_along_it_in_every_mode() {
        use super::{ArcMode, ReadAs, Standing};
        use pncad::profile::ArcSide;
        let tol = Tol::witness();
        let p = |x, y| Point2::new(x, y);
        let modes = [ArcMode::Bulge, ArcMode::Via, ArcMode::Center];
        let clean = |before: &[Step<f64>], step: Step<f64>| {
            let steps = [before, &[step]].concat();
            let standing = Standing::of(&steps, tol, 1.0e-4);
            assert_eq!(standing, Standing::Clean, "{step:?} after {before:?}");
        };
        let switched_as = |read, before: &[Step<f64>], was: Step<f64>, to: Step<f64>| {
            let around = (before, &[][..]);
            let now = super::replaced(
                super::Was::plain(&was),
                (&to, read),
                around,
                None,
                Notation::DEFAULT,
                tol,
            )
            .expect("the form moved");
            clean(before, now);
            now
        };
        let switched = |before: &[Step<f64>], was, to| switched_as(ReadAs::Loops, before, was, to);
        let turned = [
            Step::Start(p(0.0, 0.0)),
            line_to(0.013, 0.0),
            Step::Turn(0.7),
        ];
        let tangent = [&turned[..2], &[Step::Tangent]].concat();
        for before in [&turned[..], &tangent] {
            for (mode, side) in modes
                .into_iter()
                .flat_map(|m| [ArcSide::Left, ArcSide::Right].map(|s| (m, s)))
            {
                let was = Step::ArcTo(ArcData::Sweep {
                    r: 0.004,
                    side,
                    angle: 1.1,
                });
                for read in [ReadAs::Loops, ReadAs::Path] {
                    let to = Step::ArcTo(super::fresh_arc(mode));
                    let now = switched_as(read, before, was, to);
                    let turns = super::legs(&now)[0].and_then(super::Leg::turns);
                    assert!(
                        turns.is_none_or(|turns| turns == side),
                        "{now:?} from {was:?}"
                    );
                }
            }
        }

        // Its target switched home from a point on either side of the
        // heading, and back.
        let before = [
            Step::Start(p(0.0, 0.0)),
            line_to(0.013, 0.0),
            line_to(0.013, 0.007),
            Step::Toward { dx: -1.0, dy: 0.0 },
        ];
        for (mode, y) in modes
            .into_iter()
            .flat_map(|m| [0.012, 0.003].map(|y| (m, y)))
        {
            let ended = Step::ArcTo(ArcData::End {
                target: Target::Point(p(0.005, y)),
            });
            let was = switched(&before, ended, Step::ArcTo(super::fresh_arc(mode)));
            let retargeted = |step: Step<f64>, target| {
                let Step::ArcTo(mut spec) = step else {
                    panic!("an arc stays an arc: {step:?}");
                };
                *spec.target_mut().expect("the mode writes an end") = target;
                Step::ArcTo(spec)
            };
            let home = switched(&before, was, retargeted(was, Target::Start));
            let away = super::fresh_target(pncad::profile::TargetKind::Point);
            switched(&before, home, retargeted(home, away));
        }

        // An arc known by its arrival, in either form of a direction, its
        // end switched home and back, and its direction's form switched.
        let dirs = [
            Direction::Angle(1.0),
            Direction::Toward { dx: 0.3, dy: -0.4 },
        ];
        let onto = |target| Step::ArcOnto(target);
        for (before, returns, dir) in [(&turned[..], true), (&tangent, false), (&before, true)]
            .into_iter()
            .flat_map(|(before, returns)| dirs.map(|dir| (before, returns, dir)))
        {
            let ended = Step::ArcTo(ArcData::End {
                target: Target::Point(p(0.005, 0.012)),
            });
            let fresh = Target::Point(p(0.001, 0.001));
            let now = switched(before, ended, onto(super::ending(fresh, dir)));
            let Step::ArcOnto(at) = now else {
                panic!("an arc onto: {now:?}");
            };
            let written = at.dir().expect("a point is arrived at along a direction");
            assert_eq!(
                matches!(written, Direction::Angle(_)),
                matches!(dir, Direction::Angle(_)),
                "the form asked for"
            );
            let other = super::in_the_other_form(written);
            clean(before, onto(super::ending(super::end_of(&at), other)));
            // No arc leaves along the line away from the start to it.
            if !returns {
                continue;
            }
            let home = switched(before, now, onto(super::re_ended(&at, Target::Start)));
            let Step::ArcOnto(at) = home else {
                panic!("an arc onto: {home:?}");
            };
            switched(before, home, onto(super::re_ended(&at, fresh)));
        }

        // An end straight ahead is a bulge of nothing.
        for (before, end) in [
            (&tangent[..], p(0.02, 0.0)),
            (
                &[turned[0], turned[1], Step::Angle(1.0)],
                p(0.013 + 0.01 * 1.0_f64.cos(), 0.01 * 1.0_f64.sin()),
            ),
        ] {
            let was = Step::ArcTo(ArcData::End {
                target: Target::Point(end),
            });
            let now = switched(before, was, Step::ArcTo(super::fresh_arc(ArcMode::Bulge)));
            assert!(
                matches!(now, Step::ArcTo(ArcData::Bulge { b, .. }) if b == 0.0),
                "{now:?}"
            );
        }
    }

    /// **An `arc onto`'s direction outlives a switch of its end or of its
    /// form**: the end takes it along wherever both write one, and the
    /// other form names the same direction.
    #[test]
    fn an_arrival_direction_outlives_a_switch_of_its_end_or_form() {
        use super::{in_the_other_form, re_ended};
        let end = Target::Point(Point2::new(0.004, 0.015));
        // These hold no equality of their own.
        let same = |a: &dyn core::fmt::Debug, b: &dyn core::fmt::Debug| {
            assert_eq!(format!("{a:?}"), format!("{b:?}"));
        };
        for dir in [
            Direction::Angle(-2.1),
            Direction::Toward { dx: -3.0, dy: 4.0 },
        ] {
            let at = super::ending(end, dir);
            let home = re_ended(&at, Target::Start);
            same(&home, &DirectedTarget::Start { dir });
            same(&re_ended(&home, end), &at);
            let arriving = re_ended(&at, Target::StartArriving);
            same(&arriving, &DirectedTarget::<f64>::StartArriving);
        }
        let Direction::Toward { dx, dy } = in_the_other_form(Direction::Angle(-2.1)) else {
            panic!("an angle's other form is a ray");
        };
        assert!((dy.atan2(dx) + 2.1).abs() < 1.0e-15, "({dx}, {dy})");
        same(
            &in_the_other_form(Direction::Angle(core::f64::consts::FRAC_PI_2)),
            &Direction::Toward { dx: 0.0, dy: 1.0 },
        );
        same(
            &in_the_other_form(Direction::Toward { dx: -3.0, dy: 4.0 }),
            &Direction::Angle(4.0_f64.atan2(-3.0)),
        );
    }

    /// **A fresh leg to the start is shaped to the start**: an arc about a
    /// centre builds, and an ellipse arc's centre is midway to there.
    #[test]
    fn a_fresh_leg_to_the_start_is_shaped_to_the_start() {
        use super::{ArcMode, Standing};
        let tol = Tol::witness();
        let before = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.02, 0.0),
            line_to(0.02, 0.01),
        ];
        let placed = |shape| {
            let shape = (shape, super::ReadAs::Loops);
            super::placed(shape, None, (&before, &[]), None, Notation::DEFAULT, tol)
        };
        for mode in [ArcMode::Center, ArcMode::Via, ArcMode::Bulge] {
            let mut spec = super::fresh_arc(mode);
            *spec.target_mut().expect("the mode writes an end") = Target::Start;
            let step = placed(Step::ArcTo(spec));
            let steps = [&before[..], &[step]].concat();
            assert_eq!(
                Standing::of(&steps, tol, 1.0e-4),
                Standing::Clean,
                "{step:?}"
            );
        }
        let Step::EllipseTo {
            along,
            factor,
            winding,
            ..
        } = super::fresh_step(Verb::EllipseTo)
        else {
            panic!("the verb's own step");
        };
        let step = placed(Step::EllipseTo {
            c: Point2::origin(),
            along,
            factor,
            winding,
            target: Target::Start,
        });
        assert!(
            matches!(step, Step::EllipseTo { c, .. } if c.equals_exactly(Point2::new(0.01, 0.005))),
            "{step:?}"
        );
    }

    /// **Every fresh arc turns left**, whatever its mode says that by: its
    /// halfway point is right of its chord.
    #[test]
    fn a_fresh_arc_turns_left_in_every_mode() {
        use pncad::profile::ArcSide;
        let tol = Tol::witness();
        let start = Point2::new(0.0, 0.0);
        let before = [Step::Start(start), line_to(0.013, 0.0)];
        for &mode in super::ArcMode::ALL {
            if mode == super::ArcMode::End {
                continue; // takes a bound direction, which says how it turns
            }
            let step = super::placed(
                (Step::ArcTo(super::fresh_arc(mode)), super::ReadAs::Loops),
                None,
                (&before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            );
            let left = match step {
                Step::ArcTo(ArcData::Via {
                    q,
                    target: Target::Point(p),
                }) => (p.x - 0.013) * q.y - p.y * (q.x - 0.013) < 0.0,
                _ => super::legs(&step)[0].and_then(super::Leg::turns) == Some(ArcSide::Left),
            };
            assert!(left, "{mode:?}: {step:?}");
        }
    }

    /// `was` switched to `to` after `before`, by [`super::replaced`].
    fn switched(before: &[Step<f64>], was: Step<f64>, to: Step<f64>) -> Step<f64> {
        let (to, tol) = ((&to, super::ReadAs::Loops), Tol::witness());
        super::replaced(
            super::Was::plain(&was),
            to,
            (before, &[]),
            None,
            Notation::DEFAULT,
            tol,
        )
        .expect("the form moved")
    }

    /// **A number that a step was written with gives way only where the
    /// new form cannot build with it**, and then no other number does.
    #[test]
    fn a_kept_number_gives_way_only_where_the_step_cannot_build_with_it() {
        use super::{Standing, StepArg};
        use pncad::geom_core::ArcSweep;
        let tol = Tol::witness();
        let p = |x, y| Point2::new(x, y);
        let before = [Step::Start(p(0.0, 0.0)), line_to(0.02, 0.0)];
        let about = |c, target| {
            Step::ArcTo(ArcData::Center {
                c,
                winding: ArcSweep::Cw,
                target,
            })
        };
        let clean = |step| {
            let steps = [&before[..], &[step]].concat();
            let standing = Standing::of(&steps, tol, 1.0e-4);
            assert_eq!(standing, Standing::Clean, "{step:?}");
        };
        let centre = |step: Step<f64>| match step {
            Step::ArcTo(ArcData::Center {
                c,
                winding: ArcSweep::Cw,
                ..
            }) => c,
            _ => panic!("about a centre, the way it turned: {step:?}"),
        };

        // Not level between the pen and the start: the centre alone moves.
        let (unlevel, end) = (p(0.012, 0.004), Target::Point(p(0.016, 0.012)));
        let was = about(unlevel, end);
        clean(was);
        let home = switched(&before, was, about(unlevel, Target::Start));
        clean(home);
        assert_eq!(centre(home).to_array(), [0.01, 0.0]);

        // Level between them, it stays; and so it does with the end a point
        // again, which is placed on its circle.
        let level = p(0.01, -0.003);
        let away = Target::Point(p(0.01, -0.003 - 0.000_109_f64.sqrt()));
        let was = about(level, away);
        clean(was);
        let home = switched(&before, was, about(level, Target::Start));
        clean(home);
        assert!(
            centre(home).equals_exactly(level),
            "{:?} is not {level:?}",
            centre(home)
        );
        let point = super::fresh_target(pncad::profile::TargetKind::Point);
        let out = switched(&before, home, about(level, point));
        clean(out);
        assert!(
            centre(out).equals_exactly(level),
            "{:?} is not {level:?}",
            centre(out)
        );

        // A coordinate that an expression drives stays, and the other gives
        // way only where that builds.
        for (arg, moved) in [
            (StepArg::CenterY, [0.01, 0.004]),
            (StepArg::CenterX, unlevel.to_array()),
        ] {
            let was = super::Was {
                step: &about(unlevel, end),
                driven: &[arg],
            };
            let to = (&about(unlevel, Target::Start), super::ReadAs::Loops);
            let now = super::replaced(was, to, (&before, &[]), None, Notation::DEFAULT, tol)
                .expect("the form moved");
            assert_eq!(centre(now).to_array(), moved, "{arg:?}");
        }
    }

    /// **An arc whose mode is switched turns the way it did**, into and out
    /// of the mode that says it by a point.
    #[test]
    fn an_arc_switched_to_another_mode_turns_the_way_it_did() {
        use super::{ArcMode, Site};
        let tol = Tol::witness();
        let before = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.02, 0.0)];
        let site = Site::of(&before, &[], None, tol);
        let turns = |step| super::legs(&step)[0].and_then(|leg| site.turns(leg));
        let target = Target::Point(Point2::new(0.016, 0.012));
        for b in [0.4, -0.4] {
            let was = Step::ArcTo(ArcData::Bulge { target, b });
            for mode in [ArcMode::Via, ArcMode::Center, ArcMode::Radius] {
                let there = switched(&before, was, Step::ArcTo(super::fresh_arc(mode)));
                assert_eq!(turns(there), turns(was), "{there:?}");
                let back = switched(
                    &before,
                    there,
                    Step::ArcTo(super::fresh_arc(ArcMode::Bulge)),
                );
                assert_eq!(turns(back), turns(was), "{back:?} from {there:?}");
            }
        }
    }

    /// **A number stays where the step builds with it**, though the loop
    /// around the step crosses itself.
    #[test]
    fn a_loop_that_crosses_itself_moves_no_number_of_a_step() {
        let end = Target::Point(Point2::new(0.01, -0.005));
        let before = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.03, 0.0),
            line_to(0.03, 0.02),
        ];
        let after = [line_to(0.01, 0.01), Step::LineTo(Target::Start)];
        let was = Step::ArcTo(ArcData::Bulge {
            target: end,
            b: 0.1,
        });
        for mode in [super::ArcMode::Via, super::ArcMode::Center] {
            let now = super::replaced(
                super::Was::plain(&was),
                (&Step::ArcTo(super::fresh_arc(mode)), super::ReadAs::Loops),
                (&before, &after),
                None,
                Notation::DEFAULT,
                Tol::witness(),
            )
            .expect("the form moved");
            let ended = super::legs(&now)[0].and_then(super::Leg::end);
            assert_eq!(format!("{ended:?}"), format!("{:?}", Some(end)), "{now:?}");
        }
    }

    /// **Of the placings that keep the same numbers, one with which the
    /// whole loop draws is taken**, before one that only makes it no worse:
    /// a spike of the loop stands where an arc turning left would run.
    #[test]
    fn a_placing_with_which_the_whole_loop_draws_is_preferred() {
        use super::Standing;
        use pncad::geom_core::ArcSweep;
        let tol = Tol::witness();
        let before = [Step::Start(Point2::new(0.0, 0.0)), line_to(-0.02, 0.0)];
        // The arc after it is refused without it, so nothing is worse.
        let after = [
            Step::ArcTo(ArcData::Center {
                c: Point2::new(-0.01, 0.01),
                winding: ArcSweep::Cw,
                target: Target::Point(Point2::new(0.0, 0.01)),
            }),
            line_to(-0.003, 0.007),
            line_to(-0.0185, 0.005),
            line_to(0.0, 0.004),
            Step::LineTo(Target::Start),
        ];
        let was = line_to(-0.02, 0.01);
        let now = super::placed(
            (
                Step::ArcTo(super::fresh_arc(super::ArcMode::Bulge)),
                super::ReadAs::Loops,
            ),
            Some(super::Was::plain(&was)),
            (&before, &after),
            None,
            Notation::DEFAULT,
            tol,
        );
        let steps = [&before[..], &[now], &after].concat();
        assert_eq!(
            Standing::of(&steps, tol, 1.0e-4),
            Standing::Clean,
            "{now:?}"
        );
    }

    /// **As few kinds of number give way as the step needs**: a corner onto
    /// an arc about a centre, whose end is made the start, keeps the centre
    /// wherever another radius or the other way round builds with it.
    #[test]
    fn as_few_kinds_of_number_give_way_as_the_step_needs() {
        use pncad::geom_core::ArcSweep::{self, Ccw, Cw};
        let before = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.02, 0.0),
            line_to(0.03, 0.01),
            Step::Toward { dx: 0.0, dy: 1.0 },
        ];
        // The corner turns by about 60°: one that turns near a half turn
        // builds at no radius at the least ε.
        let c = Point2::new(0.02, 0.008);
        let corner = |radius, winding: ArcSweep, target| Step::FilletArc {
            radius,
            spec: ArcData::Center { c, winding, target },
        };
        let away = Target::Point(Point2::new(0.01, 0.02));
        for (radius, winding, radius_stays) in [
            (0.000_7, Ccw, true),
            (0.000_7, Cw, true),
            (0.02, Ccw, false),
            (0.02, Cw, false),
        ] {
            let was = corner(radius, winding, away);
            let now = switched(&before, was, corner(radius, winding, Target::Start));
            let steps = [&before[..], &[now]].concat();
            assert!(super::stands_clean(&steps, Tol::witness()), "{now:?}");
            assert!(
                matches!(
                    now,
                    Step::FilletArc { radius: r, spec: ArcData::Center { c: at, winding: Ccw, .. } }
                        if at.equals_exactly(c) && (r == radius) == radius_stays
                ),
                "{was:?} as {now:?}"
            );
        }
    }

    /// **The way an arc turned gives way where only the other builds**, and
    /// its end stays: turning left, the new form would leave along the leg
    /// before it, which no joint declares.
    #[test]
    fn the_way_an_arc_turns_gives_way_before_its_end() {
        let before = [Step::Start(Point2::new(0.0, 0.0)), line_to(0.02, 0.0)];
        let target = Target::Point(Point2::new(0.026, 0.008));
        let was = Step::ArcTo(ArcData::Bulge { target, b: 0.3 });
        let to = Step::ArcTo(super::fresh_arc(super::ArcMode::Via));
        let now = switched(&before, was, to);
        let site = super::Site::of(&before, &[], None, Tol::witness());
        let leg = super::legs(&now)[0].expect("an arc");
        assert_eq!(site.turns(leg), Some(pncad::profile::ArcSide::Right));
        assert_eq!(format!("{:?}", leg.end()), format!("{:?}", Some(target)));
    }

    /// **Off a bound direction, a through point stays where the arc through
    /// it leaves along that direction**, and else gives way.
    #[test]
    fn a_through_point_off_a_bound_direction_stays_where_it_fits() {
        let tol = Tol::witness();
        let before = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.02, 0.0),
            Step::Toward { dx: 0.0, dy: 1.0 },
        ];
        let state = super::tip_state_at(&before, before.len(), tol);
        // A quarter turn about (10, 0), a third of the way along.
        let on = Point2::new(0.01 + 0.01 * 30.0_f64.to_radians().cos(), 0.005);
        for (q, stays) in [(on, true), (Point2::new(0.012, 0.002), false)] {
            let was = Step::ArcFillet {
                spec: ArcData::Via {
                    q,
                    target: Target::Point(Point2::new(0.01, 0.01)),
                },
                radius: 0.001,
            };
            let now = super::placed_step(
                (Verb::ArcTo, state, super::ReadAs::Loops),
                Some(super::Was::plain(&was)),
                (&before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            );
            assert!(
                super::stands_clean(&[&before[..], &[now]].concat(), tol),
                "{now:?}"
            );
            assert!(
                matches!(now, Step::ArcTo(ArcData::Via { q: at, .. })
                    if at.equals_exactly(q) == stays),
                "{q:?} in {now:?}"
            );
        }
    }

    /// **A leg until a coordinate shares its number and its end** with a leg
    /// to a point, an arc, and a leg until the other coordinate.
    #[test]
    fn a_leg_until_a_coordinate_keeps_the_end_it_shares() {
        use pncad::profile::CoordinateAxis::{X, Y};
        let tol = Tol::witness();
        // Off (20, 0) by three across and four up.
        let before = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.02, 0.0),
            Step::Toward { dx: 3.0, dy: 4.0 },
        ];
        let state = super::tip_state_at(&before, before.len(), tol);
        let clean = |now: Step<f64>| {
            let steps = [&before[..], &[now]].concat();
            assert!(super::stands_clean(&steps, tol), "{now:?}");
        };
        let as_verb = |was: &Step<f64>, verb| {
            assert!(super::admits_at(state, verb).is_ok(), "{verb}");
            let now = super::placed_step(
                (verb, state, super::ReadAs::Loops),
                Some(super::Was::plain(was)),
                (&before, &[]),
                None,
                Notation::DEFAULT,
                tol,
            );
            clean(now);
            now
        };
        let until = |axis, at| Step::LineToCoordinate { axis, at };
        let x = 0.0263;
        let y = (x - 0.02) * 4.0 / 3.0;
        let at_end = |step: &Step<f64>| {
            let Some(Target::Point(p)) = super::legs(step)[0].and_then(super::Leg::end) else {
                panic!("a leg to a point: {step:?}");
            };
            p
        };

        // To a point, and to an arc: the number itself, and where the
        // heading takes it.
        for verb in [Verb::LineTo, Verb::ArcTo] {
            let to = as_verb(&until(X, x), verb);
            let p = at_end(&to);
            assert_eq!(p.x.to_bits(), x.to_bits(), "{to:?}");
            assert!((p.y - y).abs() < 1.0e-15, "{to:?}");
        }
        // Back, by the coordinate that the heading covers more of.
        let line = as_verb(&until(X, x), Verb::LineTo);
        let back = as_verb(&line, Verb::LineToCoordinate);
        assert!(
            matches!(back, Step::LineToCoordinate { axis: Y, at } if at.to_bits() == at_end(&line).y.to_bits()),
            "{back:?}"
        );
        // To the other coordinate of the same end, as the row's control
        // makes it: the axis moved, and the number not yet.
        let other = switched(&before, until(X, x), until(Y, x));
        clean(other);
        assert!(
            matches!(other, Step::LineToCoordinate { axis: Y, at } if (at - y).abs() < 1.0e-15),
            "{other:?}"
        );
    }

    /// **An end gives way where nothing builds to it**: a line off a bound
    /// direction lands on its ray alone.
    #[test]
    fn an_end_gives_way_where_nothing_builds_to_it() {
        let tol = Tol::witness();
        let before = [
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.02, 0.0),
            Step::Toward { dx: 0.0, dy: 1.0 },
        ];
        let was = Step::ArcTo(ArcData::End {
            target: Target::Point(Point2::new(0.03, 0.01)),
        });
        let state = super::tip_state_at(&before, before.len(), tol);
        let now = super::placed_step(
            (Verb::LineTo, state, super::ReadAs::Loops),
            Some(super::Was::plain(&was)),
            (&before, &[]),
            None,
            Notation::DEFAULT,
            tol,
        );
        assert!(
            matches!(now, Step::LineTo(Target::Point(p)) if p.x == 0.02 && p.y > 0.0),
            "{now:?}"
        );
    }

    /// **Every verb's hover is its meaning, then the states it
    /// follows** — two lines, the second naming each state the table
    /// gives the verb a row at, in [`super::tip_state_words`]'s
    /// words. Walked over every verb offered, so a verb the table gains is
    /// held to both lines the day it arrives.
    #[test]
    fn every_verb_hovers_as_its_meaning_then_the_states_it_follows() {
        for &verb in Verb::ALL.iter() {
            let hover = super::verb_hover(verb, super::ReadAs::Loops);
            let lines: Vec<&str> = hover.lines().collect();
            assert_eq!(
                lines.first().copied(),
                Some(verb.meaning()),
                "`{verb:?}`'s hover does not open on its meaning: {hover:?}"
            );
            let follows = lines.get(1).copied().unwrap_or_default();
            assert_eq!(
                lines.len(),
                2,
                "`{verb:?}`'s hover is not two lines: {hover:?}"
            );
            let listed = follows
                .strip_prefix("Can be written ")
                .and_then(|rest| rest.strip_suffix('.'))
                .unwrap_or_else(|| {
                    panic!("`{verb:?}`'s second line is not the shared form: {follows:?}")
                });
            let said: Vec<&str> = listed
                .split("; ")
                .map(|item| item.strip_prefix("or ").unwrap_or(item))
                .collect();
            let owed: Vec<&str> = verb
                .states()
                .iter()
                .map(|&state| super::tip_state_words(state))
                .collect();
            assert!(!owed.is_empty(), "`{verb:?}` follows no state at all");
            assert_eq!(
                said, owed,
                "`{verb:?}`'s second line is not its row set: {follows:?}"
            );
        }
    }

    /// **A profile drawn on a frame, held unmoved, is the committed
    /// one**: the comparison carries the base's frame and traced faces,
    /// which the editor never writes. A loop moved is still not.
    #[test]
    fn a_profile_drawn_on_a_frame_held_unmoved_is_committed() {
        use pncad::document::{DrawnOn, Operand, ProfileProgram, RecipeNodeId};
        let square = |side| {
            super::path_program(
                &[Step::Rectangle {
                    centre: Point2::origin(),
                    width: side,
                    height: side,
                }],
                crate::props::Notation::CANONICAL,
                &|_, _| None,
            )
            .expect("a finite square")
        };
        let node = RecipeNodeId::new(0, 1);
        let base = ProfileProgram {
            loops: vec![square(0.01).into()],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::output(node, 0),
                faces: vec![Operand::output(node, 0)],
            }),
        };
        let ids = base.kept_in_place();
        assert!(
            super::is_committed(&base, &base.loops, &ids),
            "the drawn profile, unmoved, is committed"
        );
        assert!(
            !super::is_committed(&base, &[square(0.02).into()], &ids),
            "a moved loop is not"
        );
    }

    /// **A count the arithmetic could not compute is not a count.**
    ///
    /// `f64::clamp` returns `self` for a `NaN` and `NaN as usize` is
    /// `0`, so a subdivision that could not be computed used to arrive
    /// as the one-segment floor — indistinguishable from the arc that
    /// genuinely needs one segment. An infinite radius arrived as the
    /// cap, indistinguishable from an arc fine enough to need it.
    ///
    /// What this row holds is that DISTINCTION, not the absence of a
    /// `NaN`: the poisoned answer is compared against one of each
    /// legitimate answer the door gives — the floor, the cap, and an
    /// ordinary count between them — because an assertion that only
    /// said "not a number came back" would pin neither.
    #[test]
    fn an_arc_that_cannot_be_measured_gets_no_count() {
        let floor = arc_points(1.0, 1.0, 2.0);
        let cap = arc_points(1.0, core::f64::consts::TAU, 1.0e-6);
        let ordinary = arc_points(1.0, 1.0, 0.1);
        let legitimate = [floor, cap, ordinary];
        for (what, radius, theta, chord) in [
            ("a radius", f64::NAN, 1.0, 0.1),
            ("a swept angle", 1.0, f64::NAN, 0.1),
            ("a chord tolerance", 1.0, 1.0, f64::NAN),
            ("an unbounded radius", f64::INFINITY, 1.0, 0.1),
        ] {
            let answer = arc_points(radius, theta, chord);
            assert!(
                !legitimate.contains(&answer),
                "{what} that is not a number answered {answer:?}",
            );
        }
    }

    /// The three legitimate answers this door gives are three
    /// different answers, which is what makes the row above a test of
    /// anything: comparing against a set whose members had collapsed
    /// would pass over a door that answers one value for everything.
    #[test]
    fn the_legitimate_answers_are_distinct() {
        let floor = arc_points(1.0, 1.0, 2.0);
        let cap = arc_points(1.0, core::f64::consts::TAU, 1.0e-6);
        let ordinary = arc_points(1.0, 1.0, 0.1);
        assert_ne!(floor, ordinary, "the floor and an ordinary count");
        assert_ne!(ordinary, cap, "an ordinary count and the cap");
        // All three pairs. A set of three has three of them, and
        // checking the two adjacent ones leaves this one unread.
        assert_ne!(floor, cap, "the floor and the cap");
    }

    /// **An ellipse arc is drawn along itself**: a leg of the loop that
    /// starts at its vertex and is met by the next one, each chord
    /// sagging less than asked at the sharp end as at the flat, in either
    /// sense, and a whole one closing on its one vertex.
    ///
    /// Red where the arc is drawn as its chord, on the circle of a
    /// semi-axis, or at the lesser semi-axis's count.
    #[test]
    fn an_ellipse_arc_is_drawn_along_itself() {
        use super::{Curved, flatten};
        use core::f64::consts::TAU;
        use pncad::geom_core::{Ellipse2, UnitVec2};
        let chord = 1.0e-3;
        for (from, sweep) in [(0.4, 2.0), (0.4, -2.0), (1.0, TAU), (1.0, -TAU)] {
            let e = Ellipse2 {
                centre: Point2::new(0.5, -2.0),
                principal: UnitVec2::of_angle(0.3),
                semi_u: 0.1,
                semi_v: 1.0,
                sweep,
            };
            let at = |anomaly: f64| e.on_phase(UnitVec2::of_angle(anomaly));
            let (a, b) = (at(from), at(from + sweep));
            let whole = sweep.abs() == TAU;
            let (vertices, legs) = if whole {
                (vec![a], vec![Some(Curved::Ellipse(e))])
            } else {
                (vec![a, b], vec![Some(Curved::Ellipse(e)), None])
            };
            let (points, marks) = flatten(&vertices, legs, chord).expect("an ellipse arc draws");
            let last = if whole { points.len() } else { marks[1] };
            let mut drawn = points[..last].to_vec();
            drawn.push(b.to_array());
            let steps = drawn.len() - 1;
            assert!((8..200).contains(&steps), "sweep {sweep}: {steps} chords");
            for (k, pair) in drawn.windows(2).enumerate() {
                #[allow(clippy::cast_precision_loss)]
                let on = |s: f64| at(from + sweep * (k as f64 + s) / steps as f64);
                let ([x0, y0], [x1, y1]) = (pair[0], pair[1]);
                let miss = (on(0.0) - Point2::new(x0, y0)).norm();
                assert!(miss < 1e-13, "sweep {sweep}, point {k}: {miss:e} off");
                let along = pncad::geom_core::Vec2::new(x1 - x0, y1 - y0);
                for s in [0.25, 0.5, 0.75] {
                    let sag = (on(s) - Point2::new(x0, y0)).perp_dot(along).abs() / along.norm();
                    assert!(sag < chord, "sweep {sweep}, chord {k}: sags {sag:e}");
                }
            }
        }
    }

    /// **The cap is reached at an ordinary δ, and what it costs is
    /// under a pixel where the camera can look closest.**
    ///
    /// A circle far past the cap's reach at the opening δ, framed
    /// alone so the scene's sphere is the circle's own box, viewed
    /// from the band's floor on a window 4320 pixels tall: one chord's
    /// sag, read in that seat's pixels at the target's depth.
    #[test]
    fn a_capped_arc_sags_under_a_pixel_at_the_closest_seat() {
        const WINDOW_HEIGHT_PX: f64 = 4320.0;
        let radius = 1.0e3;
        let count = arc_points(radius, core::f64::consts::TAU, crate::scene::INITIAL_DELTA);
        assert_eq!(
            count,
            Some(super::MAX_ARC_POINTS),
            "a {radius} m circle at the opening δ is drawn at the cap"
        );
        let box_ = bvh::Aabb {
            min_x: -radius,
            min_y: -radius,
            min_z: 0.0,
            max_x: radius,
            max_y: radius,
            max_z: 0.0,
        };
        let camera = crate::camera::Camera::default()
            .fitted(Some(box_), 16.0 / 9.0)
            .expect("a circle frames");
        let metres_per_px =
            2.0 * camera.min_distance() * (camera.fov_y() * 0.5).tan() / WINDOW_HEIGHT_PX;
        #[allow(clippy::cast_precision_loss)]
        let half_chord = core::f64::consts::PI / super::MAX_ARC_POINTS as f64;
        let sag = radius * (1.0 - half_chord.cos());
        assert!(
            sag < metres_per_px,
            "a capped circle sags {sag:e} m, {:.2} px at the closest seat",
            sag / metres_per_px
        );
    }

    /// A drawn loop over three points, ending as asked.
    fn drawn_loop(end: LoopEnd) -> PreviewLoop {
        PreviewLoop::unmapped(
            vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01]],
            vec![0, 1, 2],
            end,
        )
    }

    /// A preview over one loop, `closed` and `invalid` as planted —
    /// every combination of the two.
    fn planted(closed: bool, invalid: Option<ProfileError>) -> ProfilePreview {
        ProfilePreview {
            plane: SketchPlane::xy(),
            loops: vec![drawn_loop(if closed {
                LoopEnd::Closed
            } else {
                LoopEnd::Unfinished(Some(super::Cut {
                    refusal: PreviewError::Transition {
                        loop_: 0,
                        step: 3,
                        state: TipState::DirectedPoint,
                        verb: None,
                        after: Some(Verb::LineTo),
                        read: super::ReadAs::Loops,
                    },
                    closes: false,
                }))
            })],
            invalid,
        }
    }

    /// **A drawn preview's hold, by partition** — what validation
    /// refused asked first, so a value that is open AND invalid is loud,
    /// as an invalid closed profile is; an open one is quiet; a valid
    /// one holds nothing.
    #[test]
    fn a_drawn_previews_hold_is_read_off_one_partition() {
        let open_and_invalid = planted(false, Some(ProfileError::PlaneNotFinite));
        let hold = open_and_invalid.hold();
        assert!(matches!(hold, Some(PreviewHold::Invalid(_))), "{hold:?}");
        assert_eq!(hold.map(|hold| hold.tone()), Some(Tone::Actionable));

        let open = planted(false, None);
        assert!(matches!(open.hold(), Some(PreviewHold::Unfinished(_))));
        assert_eq!(open.hold().map(|hold| hold.tone()), Some(Tone::Advisory));

        let invalid = planted(true, Some(ProfileError::PlaneNotFinite));
        assert!(matches!(invalid.hold(), Some(PreviewHold::Invalid(_))));
        assert_eq!(
            invalid.hold().map(|hold| hold.tone()),
            Some(Tone::Actionable)
        );

        let valid = planted(true, None);
        assert!(valid.hold().is_none(), "{:?}", valid.hold());
    }

    /// **Every refusal's tone, by arm** — the mapping itself, over a
    /// value planted per arm. The two `Transition`s differ only in
    /// whether a verb was written, which is the whole rule.
    #[test]
    fn a_preview_refusal_is_loud_unless_it_only_says_the_chain_is_unfinished() {
        let transition = |verb| PreviewError::Transition {
            loop_: 0,
            step: 1,
            state: TipState::PlainPoint,
            verb,
            after: Some(Verb::Start),
            read: super::ReadAs::Loops,
        };
        for (error, tone) in [
            (transition(None), Tone::Advisory),
            (transition(Some(Verb::Tangent)), Tone::Actionable),
            (
                PreviewError::Lowering(pncad::document::RecordedProgramError::CarrierInChain),
                Tone::Actionable,
            ),
            (
                PreviewError::Resolve {
                    slot: SlotId::Distance,
                    source: EvalError::CountExprInContinuousEval,
                    read: super::ReadAs::Loops,
                },
                Tone::Actionable,
            ),
            (
                PreviewError::Unflattenable {
                    loop_: 0,
                    vertex: 1,
                    read: super::ReadAs::Loops,
                },
                Tone::Actionable,
            ),
            (
                PreviewError::Geometry {
                    loop_: 0,
                    step: 1,
                    kind: PathErrorKind::JunctionTurnWithinTolerance,
                    read: super::ReadAs::Loops,
                    rendered: String::new().into(),
                },
                Tone::Actionable,
            ),
        ] {
            assert_eq!(error.tone(), tone, "{error:?}");
            assert_eq!(error.is_unfinished(), tone == Tone::Advisory, "{error:?}");
        }
    }

    /// `two_legs` from the origin, then the `arc_fillet_arc` the form
    /// hands an author who picks that verb at its tip
    /// ([`super::fresh_step_at`]): its carriers put every corner behind
    /// the incoming ray, so it is refused at its own step, 3. Then the
    /// close.
    fn cut_at_step_3() -> Vec<Step<f64>> {
        let mut steps = two_legs(0.0, 0.0);
        let state = super::tip_state_at(&steps, steps.len(), Tol::witness());
        steps.push(super::fresh_step_at(Verb::ArcFilletArc, state));
        steps.push(Step::LineTo(Target::Start));
        steps
    }

    /// The square `two_legs(x, y)` starts, closed by `line_to Start`.
    fn square(x: f64, y: f64) -> Vec<Step<f64>> {
        let mut steps = two_legs(x, y);
        steps.extend([line_to(x, y + 0.01), Step::LineTo(Target::Start)]);
        steps
    }

    /// The preview of one path loop per entry, on the xy plane.
    fn previewed(loops: Vec<Vec<Step<f64>>>) -> Result<ProfilePreview, PreviewError> {
        super::preview(SketchPlane::xy(), &loops, Tol::witness(), 1.0e-4)
    }

    /// **A slot closing on an undeclared tangent seam is refused there,
    /// and one whose seam is declared closes with its closing arc drawn
    /// as an arc**: `arc_to(End { p: Start })` at a tangent seam draws the
    /// prefix; the same arc to `StartArriving` closes, the closing cap
    /// reaching x = 15 mm.
    #[test]
    fn a_slot_closes_with_its_arc_only_where_its_seam_is_declared() {
        let p = Point2::new;
        let pt = |x, y| Target::Point(p(x, y));
        let typed = vec![
            Step::Start(p(0.020, 0.015)),
            Step::LineTo(pt(0.040, 0.015)),
            Step::Tangent,
            Step::ArcTo(ArcData::End {
                target: pt(0.040, 0.025),
            }),
            Step::Tangent,
            Step::Line(0.020),
            Step::Tangent,
            Step::ArcTo(ArcData::End {
                target: Target::Start,
            }),
        ];
        let span = |loops: Vec<Vec<Step<f64>>>| {
            previewed(loops).map(|drawn| {
                let xs = drawn.loops[0].points.iter().map(|at| at[0]);
                (
                    xs.clone().fold(f64::INFINITY, f64::min),
                    xs.fold(f64::NEG_INFINITY, f64::max),
                    format!("{:?}", drawn.loops[0].end),
                    drawn.invalid.is_some(),
                )
            })
        };
        let mut declared = typed.clone();
        declared[7] = Step::ArcTo(ArcData::End {
            target: Target::StartArriving,
        });
        let typed = span(vec![typed]).expect("the typed slot previews");
        assert!(
            typed.2.starts_with("Refused"),
            "the issue's slot does not close: its close is refused, and the prefix is drawn: {typed:?}"
        );
        let declared = span(vec![declared]).expect("the declared slot previews");
        assert!(
            declared.2 == "Closed" && declared.0 < 0.0155,
            "a slot whose seam is declared closes, its closing cap drawn to x = 15 mm: {declared:?}"
        );
    }

    /// A drawn loop's own vertices, as points.
    fn vertex_points(drawn: &PreviewLoop) -> Vec<[f64; 2]> {
        drawn.vertices.iter().map(|&at| drawn.points[at]).collect()
    }

    /// The one loop `loops` previews to, and the refusal it carries.
    fn refused_loop(loops: Vec<Vec<Step<f64>>>) -> (PreviewLoop, PreviewError) {
        let drawn = previewed(loops).expect("the prefix draws");
        let [only] = drawn.loops.as_slice() else {
            panic!("one loop: {drawn:?}")
        };
        let refused = only
            .end
            .refusal()
            .expect("the loop carries its refusal")
            .clone();
        (only.clone(), refused)
    }

    /// **A refused step draws the prefix before it, carrying the
    /// refusal**, and the drawn preview says that refusal, loudly.
    ///
    /// Red if `preview` draws nothing for a refused loop, or if the
    /// prefix reaches past the refused step.
    #[test]
    fn a_refused_step_draws_the_prefix_before_it_carrying_the_refusal() {
        let drawn = previewed(vec![cut_at_step_3()]).expect("the prefix draws");
        let only = &drawn.loops[0];
        let refused = only.end.refusal().expect("the loop carries its refusal");
        assert!(
            matches!(
                refused,
                PreviewError::Geometry {
                    loop_: 0,
                    step: 3,
                    ..
                }
            ),
            "the fused step is what refused: {refused}"
        );
        assert_eq!(
            vertex_points(only),
            vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01]],
            "the steps before the refused one, and nothing after it"
        );
        assert!(!only.end.closes(), "no leg back to the start is drawn");
        assert!(drawn.invalid.is_none(), "a refused loop is not validated");
        let hold = drawn.hold().expect("a refused loop says its refusal");
        assert!(matches!(hold, PreviewHold::Refusal(_)), "{hold:?}");
        assert_eq!(
            hold.to_string(),
            refused.to_string(),
            "the refusal's own words"
        );
        assert_eq!(hold.tone(), Tone::Actionable);
    }

    /// **A fused step refused at its binder draws the chain before the
    /// fused step.** `fillet_arc` with a radius arrival leaves the tip
    /// an arrival awaiting its binders, and the second binder (step 5)
    /// raises the refusal, which is the fused step's own (step 3);
    /// neither prefix ending on that arrival can be closed, so the walk
    /// back ends before the fused step.
    ///
    /// Red if [`super::Short`] tries only `steps[..k]`: the
    /// preview is then an `Err` and draws nothing.
    #[test]
    fn a_fused_step_refused_at_its_binder_draws_the_chain_before_it() {
        let mut steps = two_legs(0.0, 0.0);
        steps.extend([
            Step::Tangent,
            Step::FilletArc {
                radius: 0.001,
                spec: ArcData::Radius {
                    r: 0.01,
                    side: ArcSide::Left,
                },
            },
            Step::At(Point2::new(0.0, 0.02)),
            Step::Angle(3.0),
            Step::LineTo(Target::Start),
        ]);
        let (drawn, refused) = refused_loop(vec![steps]);
        assert!(
            matches!(
                &refused,
                PreviewError::Geometry { step: 4, rendered, .. }
                    if rendered
                        .to_string()
                        .starts_with("step 4's fillet, not resolved at step 6: ")
            ),
            "the fillet refuses at its own step, raised by the binder that completes its \
             arrival: {refused}"
        );
        assert_eq!(
            vertex_points(&drawn),
            vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01]]
        );
    }

    /// **A pending `fillet` is drawn against the side its author wrote,
    /// and never against another.** A line `fillet`, its arrival bound by
    /// an `at` and a heading, then a step ill-typed after them: where the
    /// heading leaves a corner for the fillet, its arc and that side are
    /// drawn, turning the way the heading says; where it leaves none, the
    /// chain is drawn up to the corner the fillet stands on. While the
    /// heading is not written it is drawn that far too, with no arc, and
    /// says only that it is not closed.
    ///
    /// Red if the fillet is resolved against a close back to the start:
    /// the arc is then the same whatever the heading, and drawn before it
    /// is written.
    #[test]
    fn a_pending_fillet_is_drawn_against_the_side_written_and_no_other() {
        let lead = vec![
            Step::Start(Point2::new(0.0, 0.06)),
            line_to(0.0, 0.0),
            line_to(0.02, 0.0),
            line_to(0.02, 0.02),
            Step::Tangent,
            Step::Fillet { radius: 0.004 },
            Step::At(Point2::new(0.01, 0.05)),
        ];
        let legs = vec![[0.0, 0.06], [0.0, 0.0], [0.02, 0.0], [0.02, 0.02]];
        let drawn = previewed(vec![lead.clone()]).expect("the legs written draw");
        assert_eq!(drawn.loops[0].points, legs, "the heading is not written");
        assert!(
            matches!(
                drawn.loops[0].end.unfinished_refusal(),
                Some(PreviewError::Transition {
                    state: TipState::PlainPoint,
                    verb: None,
                    ..
                })
            ),
            "{:?}",
            drawn.loops[0].end
        );
        for (angle, corner) in [
            (core::f64::consts::FRAC_PI_2, false),
            (-core::f64::consts::FRAC_PI_2, false),
            (0.0, false),
            (2.6, true),
        ] {
            let mut steps = lead.clone();
            steps.extend([Step::Angle(angle), Step::LineTo(Target::Start)]);
            let (drawn, refused) = refused_loop(vec![steps]);
            if !corner {
                assert_eq!(drawn.points, legs, "at angle {angle}: {refused}");
                continue;
            }
            assert_eq!(
                drawn.legs(),
                Some(&[1, 2, 3, 5, 5, 7][..]),
                "at angle {angle}: the run in and the arc are the fillet's: {refused}"
            );
            let side = super::leg_points(&drawn, 5);
            let [from, to] = side[..] else {
                panic!("the side is straight: {side:?}")
            };
            assert_eq!(to, [0.01, 0.05], "as far as its anchor");
            let heading = libm::atan2(to[1] - from[1], to[0] - from[0]);
            assert!((heading - angle).abs() < 1.0e-9, "{heading}, not {angle}");
        }
    }

    /// **A chain that closed and then went on draws its own close.** A
    /// square closed by `line_to Start` and then given one more
    /// `line_to` is drawn closed, and so is one closed by a bulged
    /// `arc_to Start`, whose arc is kept.
    ///
    /// Red if a prefix is read only as an open path: the loop then ends
    /// one step early and does not close.
    #[test]
    fn a_chain_that_closed_and_went_on_draws_its_close() {
        let mut after_line = square(0.0, 0.0);
        after_line.push(line_to(0.005, 0.005));
        let (drawn, refused) = refused_loop(vec![after_line]);
        assert!(
            matches!(refused, PreviewError::Transition { step: 5, .. }),
            "{refused}"
        );
        assert!(drawn.end.closes(), "the authored close is drawn");
        assert_eq!(
            vertex_points(&drawn),
            vec![[0.0, 0.0], [0.01, 0.0], [0.01, 0.01], [0.0, 0.01]]
        );

        let mut after_arc = two_legs(0.0, 0.0);
        after_arc.extend([
            line_to(0.0, 0.01),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Start,
                b: 0.3,
            }),
            line_to(0.005, 0.005),
        ]);
        let (drawn, _) = refused_loop(vec![after_arc]);
        assert!(drawn.end.closes(), "the authored arc close is drawn");
        assert!(
            drawn.points.len() > drawn.vertices.len(),
            "the close is the arc, flattened: {drawn:?}"
        );
    }

    /// **A last leg that lands on the start point is drawn as the
    /// close it is**, whether a leg or a heading follows its start: every
    /// census chain whose last leg closes it
    /// ([`test_support::geometry_refused_closes`]), then a refused step. Read
    /// only as an open path, the drawn tip would stand on its own start.
    ///
    /// Red if [`super::closed_on_start`] is not consulted.
    #[test]
    fn a_last_leg_on_the_start_point_is_drawn_as_the_close() {
        for fixture in test_support::geometry_refused_closes() {
            if !fixture.closes {
                continue;
            }
            let mut steps = fixture.steps;
            steps.push(test_support::ill_typed());
            let (drawn, _) = refused_loop(vec![steps.clone()]);
            assert!(drawn.end.closes(), "{steps:?}: the leg back to the start");
            assert_eq!(vertex_points(&drawn), fixture.vertices, "{steps:?}");
        }
    }

    /// The rounded square from mid-side anchors: each side an `at`, an
    /// `angle` and a `fillet`, the last closed by `to(Start)`.
    fn rounded_square() -> Vec<Step<f64>> {
        use core::f64::consts::{FRAC_PI_2, PI};
        let mut steps = crate::test_support::filleted_sides(
            0.004,
            &[
                (0.01, 0.0, 0.0),
                (0.02, 0.01, FRAC_PI_2),
                (0.01, 0.02, PI),
                (0.0, 0.01, -FRAC_PI_2),
            ],
        );
        steps.push(Step::CloseTo);
        steps
    }

    /// **Each step's number stands at its own point**
    /// ([`super::step_points`]): on the rounded square every step has
    /// one, each `start` and `at` at the point it binds (not where a seam fillet
    /// trims the start), each `angle` and `fillet` at the point before
    /// them.
    #[test]
    fn each_step_is_numbered_at_its_own_point() {
        let steps = rounded_square();
        let drawn = previewed(vec![steps.clone()]).expect("draws");
        let points = super::step_points(&steps, &drawn.loops[0]);
        assert_eq!(
            points.iter().map(|(step, _)| *step).collect::<Vec<_>>(),
            (0..steps.len()).collect::<Vec<_>>(),
            "every step is numbered once, in order"
        );
        for (step, point) in &points {
            if let Step::Start(at) | Step::At(at) = steps[*step] {
                assert_eq!(*point, [at.x, at.y], "step {step} stands where it binds");
            }
        }
    }

    /// **A path whose last corner is a fillet closes from the form.**
    /// The rounded square from mid-side anchors, each corner a
    /// `fillet`, the last one closed by `to(Start)`: the form
    /// admits every step at the tip it lands on, and the preview draws
    /// the loop closed and valid, all four corners rounded.
    ///
    /// Red if the table drops `to(Start)` after a fillet, or if
    /// the seam fillet stops closing or validating.
    #[test]
    fn a_final_fillet_closes_from_the_form() {
        let steps = rounded_square();
        for (at, step) in steps.iter().enumerate() {
            let state = super::tip_state_at(&steps, at, Tol::witness());
            assert!(
                super::admits_at(state, step.verb()).is_ok(),
                "step {at} ({}) at {state:?}",
                step.verb()
            );
        }
        let drawn = previewed(vec![steps]).expect("the seam fillet draws");
        assert!(
            drawn.hold().is_none(),
            "closed and valid: {:?}",
            drawn.hold()
        );
        let [only] = drawn.loops.as_slice() else {
            panic!("one loop: {drawn:?}")
        };
        assert!(only.end.closes(), "the fillet's close is the loop's");
        assert_eq!(only.vertices.len(), 8, "four trimmed sides, four arcs");
    }

    /// **A refused loop blanks no other loop, and outranks an
    /// unfinished one.** Four loops: unfinished, refused, closed,
    /// refused. All four draw, and the sentence is the FIRST refused
    /// loop's, loud.
    ///
    /// Red if [`ProfilePreview::hold`] asks the unfinished chain before
    /// the refusal, or answers a later refused loop.
    #[test]
    fn a_refused_loop_outranks_an_unfinished_one_and_blanks_neither() {
        let mut ill_typed = two_legs(0.1, 0.1);
        ill_typed.extend([test_support::ill_typed(), Step::LineTo(Target::Start)]);
        let drawn = previewed(vec![
            two_legs(0.0, 0.1),
            cut_at_step_3(),
            square(0.1, 0.0),
            ill_typed,
        ])
        .expect("every loop draws");
        let ends: Vec<_> = drawn
            .loops
            .iter()
            .map(|drawn| match drawn.end {
                LoopEnd::Closed => "closed",
                LoopEnd::Open => "open",
                LoopEnd::Unfinished(_) => "unfinished",
                LoopEnd::Refused(_) => "refused",
            })
            .collect();
        assert_eq!(ends, ["unfinished", "refused", "closed", "refused"]);
        let refused = drawn.loops[1].end.refusal().expect("refused");
        assert!(
            matches!(refused, PreviewError::Geometry { loop_: 1, .. }),
            "{refused}"
        );
        let hold = drawn.hold().expect("held");
        assert_eq!(hold.to_string(), refused.to_string());
        assert_eq!(hold.tone(), Tone::Actionable);
    }

    /// Two legs from `(0, 0.1)`, then the kernel's way into `state`.
    fn two_legs_into(state: TipState) -> Vec<Step<f64>> {
        let way_in = ::profile::test_support::way_in(state).expect("a way in");
        [two_legs(0.0, 0.1), way_in].concat()
    }

    /// **The first unfinished chain says the hold, whether its tip is
    /// unclosable or not**, and a drawn unfinished chain is never the
    /// `Err` said. An open chain and a chain cut at an unclosable tip,
    /// in both orders: the hold is the first loop's. Beside a loop with
    /// nothing to draw, the `Err` is that loop's.
    ///
    /// Red if [`ProfilePreview::hold`] asks every unclosable tip before
    /// an open chain, or every open chain before an unclosable tip; or
    /// if a drawn chain's end-of-program refusal is ranked into the
    /// `Err`.
    #[test]
    fn the_first_unfinished_chain_says_the_hold() {
        let unclosable = two_legs_into(TipState::RadiusArrival);
        let said = |loops| {
            previewed(loops)
                .expect("both draw")
                .hold()
                .map(|hold| hold.to_string())
        };
        for (first, second, state) in [
            (
                two_legs(0.0, 0.1),
                unclosable.clone(),
                TipState::DirectedPoint,
            ),
            (
                unclosable.clone(),
                two_legs(0.0, 0.1),
                TipState::RadiusArrival,
            ),
        ] {
            let named = PreviewError::Transition {
                loop_: 0,
                step: first.len(),
                state,
                verb: None,
                after: first.last().map(Step::verb),
                read: super::ReadAs::Loops,
            };
            assert_eq!(said(vec![first, second]), Some(named.to_string()));
        }
        let nothing_drawn = vec![Step::Start(Point2::new(0.0, 0.0)), Step::Angle(0.0)];
        let refused = previewed(vec![unclosable, nothing_drawn]).expect_err("loop 1 draws nothing");
        assert!(
            matches!(refused, PreviewError::Transition { loop_: 1, .. }),
            "{refused}"
        );
    }

    /// **The way to close a loop that its sentence names is one a row
    /// added there has**: at every tip the table has a row for, each verb
    /// it names with no target to pick closes the chain (or is refused
    /// for its geometry alone), and no other verb does with a fresh step.
    ///
    /// Red if the sentence sends a filleted side to a picker its next row
    /// does not have, or a verb that closes is left out.
    #[test]
    fn a_loop_that_is_not_closed_names_a_close_its_next_row_offers() {
        use core::f64::consts::FRAC_PI_2;
        let tol = Tol::witness();
        let start = Step::Start(Point2::new(0.0, 0.0));
        let leg = [start, line_to(0.04, 0.0)];
        let via = |target| ArcData::Via {
            q: Point2::new(0.05, 0.01),
            target,
        };
        let after = |before: &[Step<f64>], more: &[Step<f64>]| [before, more].concat();
        let arrival = |spec| {
            after(
                &leg,
                &[
                    Step::Tangent,
                    Step::FilletArc {
                        radius: 0.001,
                        spec,
                    },
                ],
            )
        };
        let radius = arrival(super::fresh_arc(super::ArcMode::Radius));
        let point = Target::Point(Point2::new(0.05, 0.03));
        let at_start = "end the last step at \"Start (close)\"";
        let either = "end the last step at \"Start (close)\", or make it \"close with the fillet\"";
        let heading = "make the last step \"head at angle\" or \"head toward\"";
        let with_fillet = "make the last step \"close with the fillet\"";
        let filleted = after(&leg, &[Step::Tangent, Step::Fillet { radius: 0.001 }]);
        let chains = [
            (TipState::PlainPoint, vec![start], at_start),
            (TipState::DirectedPoint, leg.to_vec(), at_start),
            (
                TipState::DirectedPlain,
                vec![start, Step::Angle(0.0)],
                at_start,
            ),
            (
                TipState::DirectedIncoming,
                after(&leg, &[Step::Angle(FRAC_PI_2)]),
                at_start,
            ),
            (TipState::Open, filleted.clone(), with_fillet),
            (
                TipState::Angle,
                after(&filleted, &[Step::Angle(FRAC_PI_2)]),
                either,
            ),
            (TipState::RadiusArrival, radius.clone(), either),
            (
                TipState::RadiusArrivalAt,
                after(&radius, &[Step::At(Point2::new(0.05, 0.03))]),
                either,
            ),
            (
                TipState::RadiusArrivalDir,
                after(&radius, &[Step::Angle(FRAC_PI_2)]),
                either,
            ),
            (TipState::ViaArrival, arrival(via(point)), either),
            (
                TipState::ViaArrivalStart,
                arrival(via(Target::Start)),
                heading,
            ),
        ];
        let reached: Vec<_> = chains.iter().map(|(s, ..)| *s).collect();
        for state in Verb::ALL.iter().flat_map(|verb| verb.states()) {
            assert!(
                reached.contains(state) || *state == TipState::Entry,
                "no chain ends at {state:?}"
            );
        }
        for (state, steps, says) in chains {
            assert_eq!(super::tip_state_at(&steps, steps.len(), tol), Some(state));
            let said = PreviewError::Transition {
                loop_: 0,
                step: steps.len(),
                state,
                verb: None,
                after: steps.last().map(Step::verb),
                read: super::ReadAs::Loops,
            };
            let said = said.to_string();
            assert!(said.starts_with("loop 0 is not closed yet: "), "{said}");
            assert!(said.ends_with(&format!("Recourse: {says}")), "{said}");
            for &verb in Verb::ALL.iter() {
                if super::admits_at(Some(state), verb).is_err() || verb.is_loop_form() {
                    continue;
                }
                let with = after(&steps, &[super::fresh_step_at(verb, Some(state))]);
                let refused = super::replay(&with, tol).err().map(|e| e.kind);
                let phrase = format!("{:?}", verb.phrase());
                if [heading, with_fillet].contains(&says) && says.contains(&phrase) {
                    assert!(
                        matches!(refused, None | Some(super::ReplayErrorKind::Path(_))),
                        "{verb} at {state:?} leaves the loop open: {refused:?}"
                    );
                } else if refused.is_none() {
                    assert!(says.contains(&phrase), "{verb} at {state:?} closes, unsaid");
                }
            }
        }
    }

    /// **An unfinished chain no straight close could finish draws the
    /// legs written, and says only that it is not closed** — at every
    /// shape of such a close ([`test_support::geometry_refused_closes`]).
    /// A last leg onto the start point is drawn as the close it is. A
    /// last leg with the start behind it on its own line is merely open.
    ///
    /// Red if the chain draws nothing, draws more or fewer legs than
    /// were written, says a refusal of a close nobody wrote, or says it
    /// loud.
    #[test]
    fn a_chain_no_close_could_finish_draws_the_legs_written() {
        for fixture in test_support::geometry_refused_closes() {
            let steps = &fixture.steps;
            let drawn = previewed(vec![steps.clone()]).expect("the legs written draw");
            let only = &drawn.loops[0];
            assert_eq!(vertex_points(only), fixture.vertices, "{steps:?}");
            assert!(only.end.is_unfinished(), "{steps:?}: {:?}", only.end);
            assert_eq!(only.end.closes(), fixture.closes, "{steps:?}");
            let hold = drawn.hold().expect("an unfinished chain holds the commit");
            assert_eq!(hold.not_closed(), Some(0), "{steps:?}: {hold}");
            assert_eq!(hold.tone(), Tone::Advisory, "{steps:?}");
        }
    }

    /// **A last leg the close would run tangent to is kept, and no close is
    /// drawn** ([`test_support::tangent_closes`]): straight on from the
    /// last leg, the close is `.tangent()` and `line_to Start`; continuing
    /// the entry's first side, it is `line_to` the start declared tangent;
    /// doing both, `.tangent()` before that. Unfinished, the chain is
    /// merely open, a vertex per leg; refused at an ill-typed step after
    /// it, the drawn tip is the last leg's end.
    ///
    /// Red if a last leg is dropped, or the chain says a refusal it does
    /// not have.
    #[test]
    fn a_last_leg_a_close_would_run_tangent_to_is_kept() {
        for (steps, tip) in test_support::tangent_closes() {
            let drawn = previewed(vec![steps.clone()]).expect("the legs written draw");
            assert!(drawn.loops[0].end.is_unfinished(), "{steps:?}");
            assert_eq!(
                vertex_points(&drawn.loops[0]).len(),
                steps.len(),
                "{steps:?}: a vertex per leg"
            );
            let mut refused = steps.clone();
            refused.push(test_support::ill_typed());
            let (drawn, refusal) = refused_loop(vec![refused]);
            assert!(
                matches!(refusal, PreviewError::Transition { step, .. } if step == steps.len()),
                "{refusal}"
            );
            assert!(!drawn.end.closes(), "{steps:?}");
            assert_eq!(vertex_points(&drawn).last(), Some(&tip), "{steps:?}");
        }
    }

    /// **A fused entry's start is its incoming arc's anchor**, not the
    /// `at`, which binds the arrival. After
    /// [`test_support::fused_entry_then`], a last leg back to the `at`'s
    /// point is an ordinary leg, drawn to its end; one onto `(0, 0)` is
    /// the close, drawn closed.
    ///
    /// Red if the start is read off an `at` anywhere in the
    /// chain: the first then closes on a leg nobody wrote.
    #[test]
    fn a_fused_entrys_start_is_its_arc_anchor() {
        for (last, closes, tip) in [
            (line_to(0.01, 0.003), false, [0.01, 0.003]),
            (line_to(0.0, 0.0), true, [0.005, 0.01]),
        ] {
            let mut steps = test_support::fused_entry_then(last);
            steps.push(test_support::ill_typed());
            let (drawn, _) = refused_loop(vec![steps.clone()]);
            assert_eq!(drawn.end.closes(), closes, "{steps:?}");
            assert_eq!(vertex_points(&drawn).last(), Some(&tip), "{steps:?}");
        }
    }

    /// **A last leg no close can follow is drawn like any other**,
    /// unfinished or refused after it:
    ///
    /// - onto the start by a step that does not name the start — a
    ///   `line` by length, a `line_to` `5.5e-17` off it: every close
    ///   from there has no length, and neither step can be spelled as
    ///   the close, so the drawing is open with its tip on its start;
    /// - with the start behind it on its own line: every close
    ///   reverses it (a cusp) — including a chain that passed through
    ///   its start and went on;
    /// - one whose close turns inside the kernel's ambiguity band, which
    ///   refuses as undecided.
    ///
    /// Red if any of those legs is dropped.
    #[test]
    fn a_last_leg_no_close_can_follow_is_drawn() {
        let quarter = core::f64::consts::FRAC_PI_2;
        let mut turned = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Line(0.01),
        ];
        for _ in 0..3 {
            turned.extend([Step::Turn(quarter), Step::Line(0.01)]);
        }
        let mut off = two_legs(0.0, 0.0);
        off.extend([line_to(0.0, 0.01), line_to(5.5e-17, 0.0)]);
        let reversed = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.005, 0.01),
            line_to(0.005, 0.0),
            line_to(0.01, 0.0),
        ];
        let mut through = two_legs(0.0, 0.0);
        through.extend([line_to(0.0, 0.0), line_to(-0.01, 0.0)]);
        let banded = vec![
            Step::Start(Point2::new(0.0, 0.0)),
            line_to(0.01, 0.01),
            line_to(0.02, 0.0),
            // One ε off the start: inside the band at every ε the CI's
            // matrix runs (`1e-9` at the default ε).
            line_to(0.01, Tol::witness().eps()),
        ];
        let mut banded_short = two_legs(0.0, 0.0);
        // 0.4ε off the diagonal through the start: inside the band at
        // every ε the CI's matrix runs, as `previewed`'s
        // `Tol::witness()` reads it (`0.0010000004` at the default ε).
        banded_short.push(line_to(0.001 + 0.4 * Tol::witness().eps(), 0.001));
        let mut square = test_support::square_vertices();
        square.push([0.0, 0.0]);
        let written = |steps: &[Step<f64>]| -> Vec<[f64; 2]> {
            (steps.iter())
                .filter_map(|step| match step {
                    Step::Start(p) | Step::LineTo(Target::Point(p)) => Some(p.to_array()),
                    _ => None,
                })
                .collect()
        };
        for steps in [turned, off, reversed, through, banded, banded_short] {
            let vertices = match steps[2] {
                Step::Line(_) => square.clone(),
                _ => written(&steps),
            };
            let mut refused = steps.clone();
            refused.push(test_support::ill_typed());
            for steps in [steps, refused] {
                let drawn = previewed(vec![steps.clone()]).expect("the legs before it draw");
                let only = &drawn.loops[0];
                assert!(!only.end.closes(), "{steps:?}");
                let got = vertex_points(only);
                assert_eq!(got.len(), vertices.len(), "{steps:?}: {got:?}");
                for (got, want) in got.iter().zip(&vertices) {
                    assert!(
                        libm::hypot(got[0] - want[0], got[1] - want[1]) < 1.0e-12,
                        "{steps:?}: {got:?}"
                    );
                }
            }
        }
    }

    /// **A loop with nothing to draw does not outrank a refused step
    /// in another.** Loop 0 is refused and draws a prefix, loop 1 is a
    /// one-point chain with nothing to draw: the preview is an `Err`,
    /// and it says loop 0's refusal, not loop 1's quieter "never
    /// closes". And a closed loop that cannot be flattened beside a
    /// refused one says the refusal, not the picture's.
    ///
    /// Red if the `Err` is the first undrawable loop's own refusal, or
    /// if a flatten failure is reported ahead of a refused step.
    #[test]
    fn a_loop_with_nothing_to_draw_does_not_outrank_a_refused_step() {
        let refused = previewed(vec![
            cut_at_step_3(),
            vec![Step::Start(Point2::new(0.1, 0.1))],
        ])
        .expect_err("loop 1 has nothing to draw");
        assert!(
            matches!(
                refused,
                PreviewError::Geometry {
                    loop_: 0,
                    step: 3,
                    ..
                }
            ),
            "{refused}"
        );
        assert_eq!(refused.tone(), Tone::Actionable);

        let unflattenable = vec![
            Step::Start(Point2::new(1.0e308, 0.0)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Line(1.0e308),
            line_to(0.0, 1.0e307),
            Step::LineTo(Target::Start),
        ];
        let refused =
            previewed(vec![unflattenable, cut_at_step_3()]).expect_err("loop 0 cannot be drawn");
        assert!(
            matches!(
                refused,
                PreviewError::Geometry {
                    loop_: 1,
                    step: 3,
                    ..
                }
            ),
            "{refused}"
        );
    }

    /// **A prefix that replays and cannot be drawn reports the step
    /// refusal**, the one about something the author wrote, and not
    /// the flattener's refusal about the picture of a prefix. The
    /// prefix is a chain whose vertex past the exponent range replays
    /// and does not flatten; step 4 is ill-typed at its tip.
    ///
    /// Red if the flatten failure of a refused loop is reported as
    /// [`PreviewError::Unflattenable`].
    #[test]
    fn an_undrawable_prefix_reports_the_step_that_cut_it_short() {
        let steps = vec![
            Step::Start(Point2::new(1.0e308, 0.0)),
            Step::Toward { dx: 1.0, dy: 0.0 },
            Step::Line(1.0e308),
            line_to(0.0, 1.0e307),
            Step::At(Point2::new(0.0, 0.0)),
            Step::LineTo(Target::Start),
        ];
        let refused = previewed(vec![steps]).expect_err("nothing of this loop can be drawn");
        assert!(
            matches!(
                refused,
                PreviewError::Transition {
                    step: 4,
                    verb: Some(Verb::At),
                    ..
                }
            ),
            "{refused}"
        );
    }

    #[test]
    fn a_heading_is_a_unit_direction_at_every_finite_separation() {
        let d = core::f64::consts::FRAC_1_SQRT_2;
        // Exact subnormal multiples, so the 3-4-5 ratio is exact.
        let tiny = f64::from_bits(1);
        for (to, want) in [
            ([1.0e-320, 1.0e-320], [d, d]),
            ([5.0e-324, 5.0e-324], [d, d]),
            ([1.0e300, 1.0e300], [d, d]),
            ([3.0e-320, 0.0], [1.0, 0.0]),
            ([0.0, -3.0e-320], [0.0, -1.0]),
            ([-3072.0 * tiny, 4096.0 * tiny], [-0.6, 0.8]),
        ] {
            let got = super::heading(&[[0.0, 0.0], to], 0, false).expect("a heading");
            assert!(
                got.iter().zip(want).all(|(&g, w)| (g - w).abs() <= 1.0e-15),
                "the separation {to:?} heads {got:?}, not {want:?}"
            );
        }
        for to in [[0.0, 0.0], [f64::MAX, f64::NAN], [1.5e308, 1.5e308]] {
            assert_eq!(
                super::heading(&[[0.0, 0.0], to], 0, false),
                None,
                "the separation {to:?} has no direction"
            );
        }
        assert_eq!(
            super::heading(&[[-f64::MAX, 0.0], [f64::MAX, 0.0]], 0, false),
            None,
            "a separation whose component overflows has no direction"
        );
    }

    /// What each prefix of `steps` draws, shortest first: per drawn leg,
    /// the step that drew it and its points. A prefix that draws nothing
    /// is an empty list. One that draws and does not close says it is
    /// unfinished, and refuses no written step.
    fn written_step_by_step(steps: &[Step<f64>]) -> Vec<Vec<(usize, Vec<[f64; 2]>)>> {
        (1..=steps.len())
            .map(|end| match previewed(vec![steps[..end].to_vec()]) {
                Ok(drawn) => {
                    let lp = &drawn.loops[0];
                    if end < steps.len() {
                        assert!(lp.end.is_unfinished(), "{end} steps: {:?}", lp.end);
                        assert!(!lp.end.closes(), "{end} steps");
                    }
                    let owners = lp.legs().expect("every leg is some step's");
                    (owners.iter().enumerate())
                        .map(|(leg, &owner)| (owner, super::leg_points(lp, leg)))
                        .collect()
                }
                Err(refused) => {
                    assert!(refused.is_unfinished(), "{end} steps: {refused}");
                    Vec::new()
                }
            })
            .collect()
    }

    /// Whether two points are one, to rounding.
    fn same(a: [f64; 2], b: [f64; 2]) -> bool {
        libm::hypot(a[0] - b[0], a[1] - b[1]) < 1.0e-12
    }

    /// **An outline written a step at a time draws each side as soon as
    /// it is settled, and nothing drawn disappears** — with every corner
    /// filleted, with an arc between two filleted sides, and opening on
    /// a fused arc and its fillet. At each step, which step drew each leg
    /// is written out; and from one step to the next every leg but the
    /// last stands to the bit, and the last keeps where it starts: the
    /// step that ends its side only moves its far end. The seam's close
    /// is the one step that moves an earlier leg, the first side, whose
    /// near end its fillet trims.
    ///
    /// Red if a pending fillet blanks the chain or drops the side before
    /// it, if a leg changes hands, or if a side is drawn before both its
    /// binders are written.
    #[test]
    fn an_outline_is_drawn_side_by_side_as_it_is_written() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let p = Point2::new;
        let f = Step::Fillet { radius: 0.002 };
        let arc_side = vec![
            Step::Start(p(0.0, 0.0)),
            Step::Angle(0.0),
            Step::FilletArc {
                radius: 0.002,
                spec: ArcData::Center {
                    c: p(0.02, 0.01),
                    winding: pncad::profile::ArcSweep::Ccw,
                    target: Target::Point(p(0.04, 0.01)),
                },
            },
            Step::Tangent,
            Step::ArcFillet {
                spec: ArcData::Radius {
                    r: 0.02,
                    side: ArcSide::Left,
                },
                radius: 0.002,
            },
            Step::At(p(0.01, 0.02)),
            Step::Angle(PI),
            f,
            Step::At(p(-0.01, 0.01)),
            Step::Angle(-FRAC_PI_2),
            f,
            Step::CloseTo,
        ];
        let fused = test_support::fused_entry_then(Step::LineTo(Target::Start));
        type Row = (&'static str, Vec<Step<f64>>, Vec<Vec<usize>>);
        let rows: Vec<Row> = vec![
            (
                "every corner filleted",
                rounded_square(),
                vec![
                    vec![],
                    vec![],
                    vec![],
                    vec![],
                    vec![2, 2, 4],
                    vec![2, 2, 4],
                    vec![2, 2, 4],
                    vec![2, 2, 5, 5, 7],
                    vec![2, 2, 5, 5, 7],
                    vec![2, 2, 5, 5, 7],
                    vec![2, 2, 5, 5, 8, 8, 10],
                    vec![2, 2, 5, 5, 8, 8, 10],
                    vec![2, 2, 5, 5, 8, 8, 11, 11],
                ],
            ),
            (
                "an arc between filleted sides",
                arc_side,
                vec![
                    vec![],
                    vec![],
                    vec![2, 2, 2],
                    vec![2, 2, 2],
                    vec![2, 2, 2],
                    vec![2, 2, 2],
                    vec![2, 2, 2, 4, 4, 6],
                    vec![2, 2, 2, 4, 4, 6],
                    vec![2, 2, 2, 4, 4, 6],
                    vec![2, 2, 2, 4, 4, 7, 7, 9],
                    vec![2, 2, 2, 4, 4, 7, 7, 9],
                    vec![2, 2, 2, 4, 4, 7, 7, 10, 10],
                ],
            ),
            (
                "opening on a fused arc and its fillet",
                fused,
                vec![
                    vec![],
                    vec![],
                    vec![0, 0, 2],
                    vec![0, 0, 2, 3],
                    vec![0, 0, 2, 3, 4],
                ],
            ),
        ];
        for (name, steps, owners) in rows {
            let drawn = written_step_by_step(&steps);
            for (at, (legs, want)) in drawn.iter().zip(&owners).enumerate() {
                let got: Vec<usize> = legs.iter().map(|(owner, _)| *owner).collect();
                assert_eq!(&got, want, "{name}: after step {at}");
            }
            for (at, pair) in drawn.windows(2).enumerate() {
                let step = at + 1;
                let [before, after] = pair else {
                    unreachable!("windows of two")
                };
                for (leg, (was, now)) in before.iter().zip(after).enumerate() {
                    let what = format!("{name}: leg {leg} at step {step}");
                    let (from, to) = (&was.1, &now.1);
                    let closes_at_seam = matches!(steps[step], Step::CloseTo);
                    if leg == 0 && closes_at_seam {
                        assert!(
                            same(from[from.len() - 1], to[to.len() - 1]),
                            "{what}: the seam's fillet trims the first side's near end alone"
                        );
                    } else if leg + 1 < before.len() {
                        assert_eq!(was, now, "{what}: a settled leg stands");
                    } else {
                        assert_eq!(from[0], to[0], "{what}: the last leg starts where it did");
                    }
                }
            }
        }
    }

    /// **The last side is drawn as far as its written anchor**, whole,
    /// while its fillet is pending, and each fillet drawn is the arc the
    /// finished outline has. Red if the pending fillet trims its side,
    /// if the drawing goes past the anchor, or if a fillet is fitted to
    /// anything but the two sides written.
    #[test]
    fn a_pending_side_ends_at_its_anchor_and_a_drawn_fillet_is_the_finished_one() {
        let steps = rounded_square();
        let drawn = written_step_by_step(&steps);
        let finished = drawn.last().expect("the outline");
        for (end, anchor) in [(5, [0.02, 0.01]), (8, [0.01, 0.02]), (11, [0.0, 0.01])] {
            for legs in &drawn[end - 1..=end] {
                let (_, last) = legs.last().expect("draws");
                assert!(same(last[1], anchor), "{end} steps: {last:?}");
                for (leg, (owner, points)) in legs.iter().enumerate() {
                    if points.len() > 2 {
                        assert_eq!(points, &finished[leg].1, "{end} steps: step {owner}'s arc");
                    }
                }
            }
        }
    }

    /// **A fillet too big for its sides refuses where its second side is
    /// written, and leaves what stood before it**: the sides and fillets
    /// already drawn, the side it was to trim whole, and the refusal
    /// naming the fillet's own step. Until then nothing says it does not
    /// fit. A path that opens on `fillet` has no side to round, draws
    /// nothing, and says that.
    ///
    /// Red if the refusal blanks the drawing, or is said a step early.
    #[test]
    fn a_fillet_too_big_leaves_the_sides_before_it() {
        let mut steps = rounded_square();
        steps[5] = Step::Fillet { radius: 1.0 };
        let before = previewed(vec![steps[..7].to_vec()]).expect("draws");
        assert!(before.loops[0].end.is_unfinished(), "nothing refuses yet");
        let (after, refused) = refused_loop(vec![steps[..8].to_vec()]);
        assert!(
            matches!(refused, PreviewError::Geometry { step: 5, .. }),
            "the fillet's own step: {refused}"
        );
        assert_eq!(after.points, before.loops[0].points);
        assert_eq!(after.legs(), Some(&[2, 2, 4][..]));

        let opens = [
            Step::Start(Point2::new(0.0, 0.0)),
            Step::Fillet { radius: 0.002 },
        ];
        let refused = previewed(vec![opens.to_vec()]).expect_err("no side to round");
        assert!(
            matches!(
                refused,
                PreviewError::Transition {
                    step: 1,
                    verb: Some(Verb::Fillet),
                    ..
                }
            ),
            "{refused}"
        );
    }

    /// **every mapped leg lies on its own step's geometry**, on a closed
    /// loop, an unfinished chain, a pending fillet, and each way a
    /// refused chain's prefix is drawn (open, closed and then gone on,
    /// closed on its start), with lines, fillets and a bulge arc. The
    /// oracle is the geometry, not the replay's record: a `line to`'s leg
    /// runs on the segment from the corner before it to its target; a
    /// fillet's leg is an arc within its radius of the corner it rounds;
    /// an arc's leg is an arc off its chord. Every case draws, and every
    /// drawing has a map.
    #[test]
    fn every_mapped_leg_lies_on_its_own_steps_geometry() {
        let p = Point2::new;
        let start = Step::Start(p(0.0, 0.0));
        let lt = |x: f64, y: f64| Step::LineTo(Target::Point(p(x, y)));
        let f = Step::Fillet { radius: 0.004 };
        let close = Step::LineTo(Target::Start);
        let arc = Step::ArcTo(ArcData::Bulge {
            target: Target::Point(p(0.03, 0.02)),
            b: 0.5,
        });
        use core::f64::consts::{FRAC_PI_2, PI};
        let sides = |radii: [f64; 4]| -> Vec<Step<f64>> {
            let mut steps = test_support::filleted_sides(
                0.0,
                &[
                    (0.01, 0.0, 0.0),
                    (0.02, 0.01, FRAC_PI_2),
                    (0.01, 0.02, PI),
                    (0.0, 0.01, -FRAC_PI_2),
                ],
            );
            for (side, radius) in steps.chunks_exact_mut(3).zip(radii) {
                side[2] = Step::Fillet { radius };
            }
            steps
        };
        let with = |mut steps: Vec<Step<f64>>, more: &[Step<f64>]| {
            steps.extend_from_slice(more);
            steps
        };
        let square = sides([0.004; 4]);
        let cases: Vec<(&str, Vec<Step<f64>>)> = vec![
            (
                "rounded square, closed",
                with(square.clone(), &[Step::CloseTo]),
            ),
            ("rounded square, pending its last fillet", square.clone()),
            (
                "rounded square, its last side unfilleted",
                square[..11].to_vec(),
            ),
            ("rounded square, three sides", square[..9].to_vec()),
            (
                "rounded square, a fillet too big",
                with(sides([0.004, 0.004, 1.0, 0.004]), &[Step::CloseTo]),
            ),
            (
                "rounded square, a fillet after a fillet",
                with(
                    square[..9].to_vec(),
                    &[Step::Fillet { radius: 0.004 }, Step::CloseTo],
                ),
            ),
            (
                "rounded square, refused by a leg after its close",
                with(square.clone(), &[Step::CloseTo, lt(0.01, 0.01)]),
            ),
            (
                "closed then went on",
                vec![
                    start,
                    lt(0.03, 0.0),
                    lt(0.03, 0.02),
                    lt(0.0, 0.02),
                    close,
                    lt(0.01, 0.01),
                ],
            ),
            (
                "lands on its start",
                vec![start, lt(0.03, 0.0), lt(0.03, 0.02), lt(0.0, 0.0)],
            ),
            (
                "lands on its start, then a zero leg",
                vec![
                    start,
                    lt(0.03, 0.0),
                    lt(0.03, 0.02),
                    lt(0.0, 0.0),
                    lt(0.0, 0.0),
                ],
            ),
            (
                "unfinished lines, a zero leg",
                vec![start, lt(0.03, 0.0), lt(0.03, 0.0), lt(0.0, 0.02)],
            ),
            (
                "an arc, unfinished",
                vec![start, lt(0.03, 0.0), arc, lt(0.0, 0.02)],
            ),
            (
                "an arc, refused after",
                vec![start, lt(0.03, 0.0), arc, lt(0.03, 0.02), close],
            ),
            (
                "a pending fillet after lines",
                vec![start, lt(0.03, 0.0), lt(0.03, 0.02), Step::Tangent, f],
            ),
        ];
        let off_segment = |m: [f64; 2], a: Point2<f64>, b: Point2<f64>| -> f64 {
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len2 = dx * dx + dy * dy;
            let t = if len2 == 0.0 {
                0.0
            } else {
                (((m[0] - a.x) * dx + (m[1] - a.y) * dy) / len2).clamp(0.0, 1.0)
            };
            ((m[0] - a.x - t * dx).powi(2) + (m[1] - a.y - t * dy).powi(2)).sqrt()
        };
        let mut bad = Vec::new();
        for (name, steps) in cases {
            let drawn = previewed(vec![steps.clone()])
                .unwrap_or_else(|refused| panic!("{name}: draws nothing ({refused:?})"));
            let lp = &drawn.loops[0];
            // The corner the chain stands on after each step.
            let mut corners = Vec::with_capacity(steps.len());
            for step in &steps {
                let before = corners.last().copied().unwrap_or(p(0.0, 0.0));
                corners.push(match step {
                    Step::Start(q) | Step::At(q) => *q,
                    Step::LineTo(Target::Point(q)) => *q,
                    Step::LineTo(Target::Start) => p(0.0, 0.0),
                    Step::ArcTo(ArcData::Bulge {
                        target: Target::Point(q),
                        ..
                    }) => *q,
                    _ => before,
                });
            }
            let legs = lp
                .legs
                .clone()
                .unwrap_or_else(|| panic!("{name}: no map ({:?})", lp.end));
            for (leg, &owner) in legs.iter().enumerate() {
                let points = super::leg_points(lp, leg);
                let mid = if points.len() == 2 {
                    [
                        (points[0][0] + points[1][0]) / 2.0,
                        (points[0][1] + points[1][1]) / 2.0,
                    ]
                } else {
                    points[points.len() / 2]
                };
                let prev = corners[owner.saturating_sub(1)];
                // A side `at P, angle θ, fillet` owns legs on the line
                // through P along θ, and the arc it rounds; the side is
                // the `at` and heading last bound at or before the owner.
                let side_line = |m: [f64; 2]| -> Option<f64> {
                    let anchor = steps[..=owner].iter().rev().find_map(|step| match step {
                        Step::Start(q) | Step::At(q) => Some(*q),
                        _ => None,
                    })?;
                    let theta = steps[..=owner].iter().rev().find_map(|step| match step {
                        Step::Angle(theta) => Some(*theta),
                        _ => None,
                    })?;
                    Some(((m[0] - anchor.x) * theta.sin() - (m[1] - anchor.y) * theta.cos()).abs())
                };
                let fine = match steps[owner] {
                    Step::LineTo(_) => {
                        points.len() == 2 && off_segment(mid, prev, corners[owner]) < 1e-9
                    }
                    // A fillet's arc starts where its own side ends.
                    Step::Fillet { .. } | Step::CloseTo if points.len() > 2 => {
                        side_line(points[0]).is_some_and(|off| off < 1e-9)
                    }
                    Step::Start(_) | Step::At(_) | Step::Angle(_) | Step::Fillet { .. } => {
                        points.len() == 2 && side_line(mid).is_some_and(|off| off < 1e-9)
                    }
                    Step::ArcTo(_) => {
                        points.len() > 2 && off_segment(mid, prev, corners[owner]) > 1e-6
                    }
                    _ => false,
                };
                // Every segment of the leg clicks to the owner.
                let first = lp.vertices[leg];
                let clicks_owner = (first..first + points.len() - 1)
                    .all(|segment| super::step_of_segment(lp, segment) == Some(owner));
                if !fine || !clicks_owner {
                    bad.push(format!(
                        "{name}: leg {leg} ({} points, mid {mid:?}) is said to be step {owner}, {:?}",
                        points.len(),
                        steps[owner]
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
