//! **A profile drawn on a frame, reading the traces of faces** (D10,
//! "Constructing a coincidence"; `[variables.kinds]`).
//!
//! A trace is a face's carrier cut by the frame's `xy` plane, read in
//! closed form from the carrier the evaluation holds at its lane scalar
//! (`topo::boolean::trace`), on the one nappe of a cone the face holds. It is never a variable and never stored:
//! every resolution reads it again, so a moved or resized traced body
//! moves the profile with it.
//!
//! Three document forms read one, and each lowers to a step of the
//! profile's own vocabulary, so the replay and everything after it see
//! an ordinary program:
//!
//! - a straight piece running to [`ProgramTarget::OnTrace`] lowers to
//!   `line(len)`, its length the distance along its heading to the
//!   crossing; [`ProgramTarget::AtX`] and [`ProgramTarget::AtY`] the same
//!   to a written sketch coordinate;
//! - an arc about a centre running to [`ProgramTarget::OnTrace`] lowers
//!   to `arc_to(Center)`, its endpoint the crossing;
//! - [`ProgramStep::AlongTrace`] lowers to `toward(dx, dy)`, the trace's
//!   tangent at the crossing the previous piece reached.
//!
//! A piece's pen and heading are the replay's own: the prefix before
//! the step is replayed ([`profile::path::program::pen`]), guided by the first pass's
//! record on a lane's second pass. A prefix that refuses is left to the
//! program's own replay, which refuses at the same step.
//!
//! A written coordinate reads no trace, so a free profile reaches one
//! too; what every such step reads is an evaluation's replay of its
//! prefix ([`Traces`]), and a resolution outside one refuses it
//! ([`TraceStepFault::Unevaluated`]).

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Margin, Point2, Point3, RigidMotion, Sign, Tol, Vec2, Vec3};
use profile::{ArcSweep, Step};
use topo::boolean::trace::{self as kernel, Passage, TraceFault};

use crate::expr::VarEnv;
use crate::program::{
    ProgramArcData, ProgramResolveFault, ProgramStep, ProgramTarget, TraceCrossing, TracePassage,
    TraceSense, program_index,
};

geom_core::decisions! {
    /// **What a trace step decides of its own.**
    pub enum TraceRead {
        /// Whether the pen stands off a written coordinate's line: its
        /// distance from it.
        OffCoordinate,
        /// Whether a heading meets a written coordinate's line farther off
        /// than any two points of the session box stand apart.
        PastTheBox,
        /// Whether a heading meets a written coordinate's line ahead of
        /// the pen: the distance along the heading.
        Reaches,
        /// Whether the place where they meet is fixed by the numbers
        /// written: how far rounding in them moves it, against the run's
        /// rounding reach.
        PlacedOnCoordinate,
    }
}

/// **One traced face, as the evaluation read it** at its lane scalar:
/// the carrier in its body's coordinates, the face's sense and the
/// nappe of a cone it holds, and the maps between the sketch's
/// coordinates (the frame's) and the body's.
#[derive(Debug, Clone)]
pub struct TracedFace<T: geom_core::Real> {
    /// The face's carrier, in its body's coordinates, or the kind of a
    /// carrier with no closed form, which a step reading it refuses.
    pub surface: Result<geom::Surface<T>, geom::SurfaceKind>,
    /// The face's orientation sense.
    pub sense: bool,
    /// The nappe of a cone carrier the face holds, which a step reads
    /// alone, or `None` where it reads the whole carrier
    /// ([`kernel::face_held`]); or why the face names none, which a step
    /// reading it refuses.
    pub nappe: Result<Option<geom_brep::Nappe>, TraceFault>,
    /// The region the face can occupy, in its body's coordinates
    /// ([`topo::face_cover`]), or why it has none: the extent a piece's
    /// decisions about the face are levered over, which a step reading
    /// none refuses.
    pub cover: topo::FaceCovered<T>,
    /// The sketch's coordinates into the body's.
    pub sketch_to_body: RigidMotion<T>,
    /// The body's coordinates into the sketch's.
    pub body_to_sketch: RigidMotion<T>,
}

/// **What an evaluation's resolution of a profile reads** for the steps
/// that lower against the pen: its traced faces, by place
/// ([`crate::DrawnOn::faces`]), where it is drawn on a frame; each
/// loop's replay record where a lane's second pass replays guided; and
/// the run's tolerance.
#[derive(Debug, Clone, Copy)]
pub struct Traces<'a, T: geom_core::Real> {
    /// The traced faces, or none for a profile drawn on no frame.
    pub faces: Option<&'a [TracedFace<T>]>,
    /// Each loop's record, on a guided pass.
    pub records: Option<&'a [profile::ReplayStructure]>,
    /// The run's tolerance, and its linear band.
    pub tol: Tol,
    /// The band every trace decision is read under.
    pub band: Band,
}

/// **Why a step reading a trace refused**, naming the step and, where
/// it reads one, the face.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceRefusal {
    /// The loop.
    pub loop_: u32,
    /// The authored step.
    pub step: u32,
    /// The traced face, by place, where the step reads one.
    pub face: Option<u32>,
    /// Why.
    pub fault: TraceStepFault,
}

/// What [`TraceRefusal`] refuses.
#[derive(Debug, Clone, PartialEq)]
pub enum TraceStepFault {
    /// The step reads a trace, and the profile is drawn on no frame.
    Undrawn,
    /// The step lowers against the pen its prefix leaves (a trace, or a
    /// written coordinate along a heading), and was resolved outside an
    /// evaluation, which is the only resolution that replays the prefix
    /// (a form's preview, the pieces an edit door reads).
    Unevaluated,
    /// The step reads a face the profile does not trace.
    NoSuchFace {
        /// How many faces it traces.
        traced: usize,
    },
    /// The pen has no position here: the entry, or a direction bound
    /// first.
    NoPen,
    /// The piece has no heading to run along: a straight piece to a
    /// crossing runs along the direction bound before it.
    NoHeading,
    /// The verb does not run along a heading or about a centre to a
    /// point it finds: a trace target in a tangent arc, an arc onto, a
    /// fillet's spec, or a coordinate target in an arc.
    NotARun,
    /// The step heads along a trace the previous piece did not run onto.
    OffTrace,
    /// The piece takes no crossing of the face's carrier, and the frame's
    /// plane is shown to miss it in the session box: there is no trace there
    /// for any piece to run onto. Said in the place of what the piece's own
    /// reading made of a carrier that its plane does not reach (no crossing,
    /// a graze, a sign in the band).
    NoTrace,
    /// The piece makes fewer such crossings than the one written.
    NoSuchCrossing {
        /// The crossing written.
        crossing: TraceCrossing,
        /// How many crossings of that passage the piece makes.
        found: usize,
    },
    /// The piece runs onto the trace where it has no tangent: a cone's
    /// apex. (A node of the trace, or the plane tangent to the carrier
    /// there, is a crossing the piece grazes:
    /// [`TraceFault::Grazing`].)
    NoTangent,
    /// The heading is shown not to reach the written coordinate: it meets
    /// the coordinate's line behind the pen, or past the session box.
    Unreached,
    /// The pen already stands on the written coordinate, so there is no
    /// piece to run.
    OnCoordinate,
    /// The heading meets the written coordinate's line at so shallow an
    /// angle that rounding in the numbers written moves the place past the
    /// run's tolerance ([`Tol::rounding_reach`]).
    Shallow,
    /// Whether, or where, the heading reaches the written coordinate cannot
    /// be told: the pen stands in the band of its line, or they meet at the
    /// session box's edge.
    ReachUndecided(geom_core::Indeterminate),
    /// The carrier could not be read along the piece
    /// ([`TraceFault`]): no closed form, a grazing crossing, a sign in
    /// the sliver band.
    Carrier(TraceFault),
    /// The face has no cover to lever the piece's decisions over
    /// ([`topo::FaceUncovered`]).
    Uncovered(topo::FaceUncovered),
}

impl core::fmt::Display for TraceRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "loop {} step {}", self.loop_, self.step)?;
        if let Some(face) = self.face {
            write!(f, " (traced face {face})")?;
        }
        write!(f, ": {}", self.fault)
    }
}

impl core::error::Error for TraceRefusal {}

impl core::fmt::Display for TraceStepFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use crate::sentence::Recourse;
        let recourse = match self {
            TraceStepFault::Undrawn => {
                f.write_str("reads a trace, and the profile is drawn on no frame")?;
                "draw the profile on a frame of the traced face's space"
            }
            TraceStepFault::Unevaluated => {
                f.write_str("lowers against the pen, which only an evaluation replays")?;
                "evaluate the document to read the step"
            }
            TraceStepFault::NoSuchFace { traced } => {
                write!(
                    f,
                    "reads a face the profile does not trace (it traces {traced})"
                )?;
                "add the face to the faces the profile traces, or read one it traces"
            }
            TraceStepFault::NoPen => {
                f.write_str("the pen has no position here")?;
                "start the chain at a point before it runs to a trace"
            }
            TraceStepFault::NoHeading => {
                f.write_str("the piece has no heading to run along")?;
                "give a direction before the \"line to\" (`line_to`), or continue smoothly (`tangent`) to run \
                 on off a piece's end"
            }
            TraceStepFault::NotARun => {
                f.write_str("this verb does not run along a heading to a point it finds")?;
                "run to it with \"line to\" (`line_to`) along a heading, as after \"continue smoothly\" \
                 (`tangent`), or an arc about a centre"
            }
            TraceStepFault::OffTrace => {
                f.write_str("heads along a trace the previous piece did not run onto")?;
                "run the previous piece onto the trace first"
            }
            TraceStepFault::NoTrace => {
                f.write_str("the frame's plane misses the face")?;
                "move the frame so its plane cuts the face"
            }
            TraceStepFault::NoSuchCrossing { crossing, found } => {
                write!(
                    f,
                    "the piece {} the face {found} time(s), not {}",
                    crossing.passage.word(),
                    crossing.nth
                )?;
                "name a crossing the piece makes, or turn its heading"
            }
            TraceStepFault::NoTangent => {
                f.write_str("the trace has no tangent at the crossing")?;
                "run onto the trace at another crossing, or move the frame"
            }
            TraceStepFault::Unreached => {
                f.write_str("the heading never reaches the coordinate ahead of the pen, inside the session box")?;
                "turn the heading toward the coordinate"
            }
            TraceStepFault::OnCoordinate => {
                f.write_str("the pen already stands on the coordinate")?;
                "write another coordinate, or the piece's end as a point"
            }
            TraceStepFault::Shallow => {
                f.write_str("the heading meets the coordinate at too shallow an angle to place the piece's end")?;
                "write the piece's end as a point, or turn the heading toward the coordinate"
            }
            // The escalation states its own recourse.
            TraceStepFault::ReachUndecided(diag) => {
                return write!(
                    f,
                    "where the heading reaches the coordinate is too close to call: {diag}"
                );
            }
            TraceStepFault::Carrier(TraceFault::Unsupported { carrier }) => {
                return write!(
                    f,
                    "a {} carrier has no closed-form trace. There is no way through yet",
                    carrier.name()
                );
            }
            TraceStepFault::Carrier(fault @ TraceFault::Unbounded { .. }) => {
                write!(f, "{fault}")?;
                "rebuild the face whose carrier this is, from finite data"
            }
            // The escalation states its own recourse.
            TraceStepFault::Carrier(fault @ TraceFault::Escalated(_)) => {
                return write!(f, "{fault}");
            }
            // An arc's frame: its pen on its centre names no seam, and a
            // sketch plane with no normal names no axis. An in-band length
            // is the band's escalation, in its own words.
            TraceStepFault::Carrier(TraceFault::Frame(geom_core::OrthonormalizeError {
                axis,
                error,
            })) => {
                use geom_core::{OrthoAxis, UnitVec3Error};
                if let UnitVec3Error::Escalated(diag) = error {
                    return write!(f, "{}", TraceFault::Escalated(*diag));
                }
                let finite = matches!(error, UnitVec3Error::Degenerate);
                match (axis, finite) {
                    (OrthoAxis::V, true) => {
                        f.write_str("the arc's pen stands on its centre, so it has no radius")?;
                        "draw the arc from a pen off its centre"
                    }
                    (OrthoAxis::V, false) => {
                        f.write_str("the arc's radius is not a finite length")?;
                        "draw the arc from a pen a finite distance off its centre"
                    }
                    (OrthoAxis::U, _) => {
                        f.write_str("the arc's sketch plane has no normal direction")?;
                        "rebuild the frame the sketch is drawn on"
                    }
                }
            }
            TraceStepFault::Carrier(fault) => {
                write!(f, "{fault}")?;
                "turn the piece so it crosses the face, or move the frame"
            }
            TraceStepFault::Uncovered(why) => {
                write!(f, "the face's region cannot be bounded: {why}")?;
                "rebuild the face from finite, certified geometry"
            }
        };
        write!(f, ". {}", Recourse(recourse))
    }
}

impl core::error::Error for TraceStepFault {}

/// Whether `t` is a target that reads a face's trace.
fn on_trace<S>(t: &ProgramTarget<S>) -> bool {
    matches!(t, ProgramTarget::OnTrace { .. })
}

/// **The faces, by place, whose traces `step`'s targets run onto**, in
/// target order: every one, so a step of two targets is read whole.
pub(crate) fn crossed_faces<S>(step: &ProgramStep<S>) -> Vec<u32> {
    targets(step)
        .into_iter()
        .filter_map(|target| match target {
            ProgramTarget::OnTrace { face, .. } => Some(*face),
            _ => None,
        })
        .collect()
}

/// **Whether `step` reads a face's trace**: only a profile drawn on a
/// frame has one to read.
pub(crate) fn step_reads_a_trace<S>(step: &ProgramStep<S>) -> bool {
    matches!(step, ProgramStep::AlongTrace { .. }) || step_targets(step, on_trace)
}

/// **Whether `step` lowers against the pen its prefix leaves**: a trace,
/// or a written coordinate along a heading. Only an evaluation's
/// resolution replays the prefix ([`Traces`]).
pub(crate) fn step_runs_from_the_pen<S>(step: &ProgramStep<S>) -> bool {
    crate::step_handle::pen_run(crate::step_handle::shape_of_program(step)).is_some()
}

/// Whether a target of `step` is one `is` names.
fn step_targets<S>(step: &ProgramStep<S>, is: fn(&ProgramTarget<S>) -> bool) -> bool {
    targets(step).into_iter().any(is)
}

/// **The targets `step` writes**, in order.
fn targets<S>(step: &ProgramStep<S>) -> Vec<&ProgramTarget<S>> {
    fn spec_target<S>(spec: &ProgramArcData<S>) -> Option<&ProgramTarget<S>> {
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
        ProgramStep::LineTo(t)
        | ProgramStep::EllipseTo { target: t, .. }
        | ProgramStep::ArcOnto(t) => vec![t],
        ProgramStep::ArcTo(spec)
        | ProgramStep::FilletArc { spec, .. }
        | ProgramStep::ArcFillet { spec, .. } => spec_target(spec).into_iter().collect(),
        ProgramStep::ArcFilletArc { spec, spec2, .. } => spec_target(spec)
            .into_iter()
            .chain(spec_target(spec2))
            .collect(),
        ProgramStep::AlongTrace { .. }
        | ProgramStep::At(_)
        | ProgramStep::Angle(_)
        | ProgramStep::Toward { .. }
        | ProgramStep::Tangent
        | ProgramStep::Cusp
        | ProgramStep::Turn(_)
        | ProgramStep::Line(_)
        | ProgramStep::Fillet(_)
        | ProgramStep::FarEndTo(_)
        | ProgramStep::CloseTo => Vec::new(),
    }
}

/// **Whether a step found from the pen is a run here**: the order
/// refusals its lowering earns from the step's shape and the tip it
/// leaves from alone, asked by [`resolve_chain`] before it reads a
/// value, and with values erased by [`pen_fault_at`]. `ran_onto`
/// is whether the step before ended on a trace
/// ([`crate::step_handle::PenRun::reaches_a_trace`]).
///
/// # Errors
///
/// [`TraceStepFault::NoPen`], [`TraceStepFault::OffTrace`],
/// [`TraceStepFault::NoHeading`] or [`TraceStepFault::NotARun`].
pub(crate) fn pen_order(
    run: crate::step_handle::PenRun,
    ran_onto: bool,
    at: profile::PenAt,
) -> Result<(), TraceStepFault> {
    use crate::step_handle::PenRun;
    if at == profile::PenAt::NoPen {
        return Err(TraceStepFault::NoPen);
    }
    match run {
        PenRun::Heading if !ran_onto => Err(TraceStepFault::OffTrace),
        PenRun::Leg { .. } if at != profile::PenAt::Heading => Err(TraceStepFault::NoHeading),
        PenRun::NotARun => Err(TraceStepFault::NotARun),
        PenRun::Heading | PenRun::Leg { .. } | PenRun::Arc => Ok(()),
    }
}

/// **The first step of `shapes`, one kernel loop's steps with values
/// erased, whose pen order is wrong at every value** ([`pen_order`]), each
/// pen step judged at the state the value-free walk leaves its tip in
/// ([`profile::chain_states`], [`profile::TipState::pen`]). The walk
/// stops at the first step it refuses, so a pen step past it is not
/// judged. Asked by the walk of a program's shape
/// ([`crate::ProfileProgram::structure`]). `at` is the loop's written
/// address: the answer is the kernel step that refuses, and the refusal,
/// which names the written step it draws.
pub(crate) fn pen_fault_at(
    shapes: &[crate::StepShape],
    at: &crate::LoopWrittenAt,
) -> Option<(usize, TraceRefusal)> {
    use crate::step_handle::{PenRun, pen_run, step_kernel};
    let forms: Vec<profile::StepForm> = shapes.iter().copied().map(step_kernel).collect();
    let states = profile::chain_states(&forms);
    states.iter().enumerate().find_map(|(i, state)| {
        let run = pen_run(shapes[i])?;
        let ran_onto = i
            .checked_sub(1)
            .and_then(|p| pen_run(shapes[p]))
            .is_some_and(PenRun::reaches_a_trace);
        pen_order(run, ran_onto, state.pen()).err().map(|fault| {
            let refusal = TraceRefusal {
                loop_: at.loop_(),
                step: at.written_step(i),
                face: None,
                fault,
            };
            (i, refusal)
        })
    })
}

/// **One chain loop resolved, reading its traces** at the lane scalar.
/// Each step that reads no trace resolves as every step does; each that
/// reads one lowers as the module docs say. `loop_` is the written loop
/// every refusal names, and `kernel_loop` the loop the guided pass's
/// record is read at ([`crate::WrittenAt`]).
///
/// # Errors
///
/// [`ProgramResolveFault::Expr`] for an expression that does not resolve, and
/// [`ProgramResolveFault::Trace`] for a step whose trace refuses.
pub(crate) fn resolve_chain<
    T: profile::ArcCarrierScalar + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing,
>(
    steps: &[ProgramStep],
    env: &VarEnv<T>,
    loop_: u32,
    kernel_loop: usize,
    traces: Option<&Traces<'_, T>>,
) -> Result<Vec<Step<T>>, ProgramResolveFault> {
    let mut out: Vec<Step<T>> = Vec::with_capacity(steps.len());
    // The crossing the previous piece ran onto: its face, and the face's
    // outward gradient there, in the body's coordinates.
    let mut reached: Option<(u32, Vec3<T>)> = None;
    for (i, s) in steps.iter().enumerate() {
        let step = program_index(i);
        let ran_onto = reached.take();
        let Some(run) = crate::step_handle::pen_run(crate::step_handle::shape_of_program(s)) else {
            out.push(crate::program::res_chain_step(s, env, loop_, step)?);
            continue;
        };
        let refuse = |face: Option<u32>, fault| {
            ProgramResolveFault::Trace(TraceRefusal {
                loop_,
                step,
                face,
                fault,
            })
        };
        let Some(traces) = traces else {
            return Err(refuse(None, TraceStepFault::Unevaluated));
        };
        let band = traces.band;
        let face = |at: u32| {
            let faces = traces
                .faces
                .ok_or_else(|| refuse(Some(at), TraceStepFault::Undrawn))?;
            faces.get(at as usize).ok_or_else(|| {
                refuse(
                    Some(at),
                    TraceStepFault::NoSuchFace {
                        traced: faces.len(),
                    },
                )
            })
        };
        // The pen after the prefix. A prefix that refuses is returned
        // as the resolution: `pen` replays exactly `out` under the same
        // record and tolerance the program's own replay runs (`replay`
        // or `replay_guided`), and the replay is sequential, so that
        // replay refuses at the same step with the same `ReplayError`,
        // typed as every profile's replay refusal is. Refusing here
        // instead would be a second, differently typed report of one
        // refusal (`ReplayError<T>` is the lane's, and this fault is
        // the document's).
        let record = traces.records.and_then(|r| r.get(kernel_loop));
        let pen = match profile::path::program::pen(&out, record, traces.tol) {
            Ok(pen) => pen,
            Err(_) => return Ok(out),
        };
        let at = pen.map_or(profile::PenAt::NoPen, |pen| pen.state.pen());
        pen_order(run, ran_onto.is_some(), at).map_err(|fault| refuse(None, fault))?;
        let Some(pen) = pen else {
            unreachable!("`pen_order` refuses a tip with no pen")
        };
        let res = |e: &crate::VarId, arg: crate::StepArg| {
            crate::expr::eval_var::<T>(*e, arg.dimension(), env).map_err(|source| {
                ProgramResolveFault::Expr {
                    slot: crate::SlotId::Profile { loop_, step, arg },
                    source,
                }
            })
        };
        let lowered = match s {
            ProgramStep::AlongTrace { sense } => {
                let Some((at, outward)) = ran_onto else {
                    unreachable!("`pen_order` refuses a heading off a trace")
                };
                let tangent = tangent(face(at)?, outward, *sense);
                Step::Toward {
                    dx: tangent.x,
                    dy: tangent.y,
                }
            }
            ProgramStep::LineTo(target) => {
                let Some(heading) = pen.heading else {
                    unreachable!("`pen_order` refuses a leg with no heading")
                };
                let len = match target {
                    ProgramTarget::OnTrace { face: at, crossing } => {
                        // question-mark: not-a-search — resolve_chain's steps are each read from
                        // the pen the step before left.
                        let hit = ray_to(face(*at)?, pen.at, heading, *crossing, band)
                            .map_err(|fault| refuse(Some(*at), fault))?;
                        reached = Some((*at, hit.outward));
                        hit.along
                    }
                    ProgramTarget::AtX(x) => {
                        let x = res(x, crate::StepArg::TargetX)?;
                        // question-mark: not-a-search — resolve_chain's steps are each read from
                        // the pen the step before left.
                        reach(x, (pen.at.x, heading.get().x), band, traces.tol)
                            .map_err(|f| refuse(None, f))?
                    }
                    ProgramTarget::AtY(y) => {
                        let y = res(y, crate::StepArg::TargetY)?;
                        // question-mark: not-a-search — resolve_chain's steps are each read from
                        // the pen the step before left.
                        reach(y, (pen.at.y, heading.get().y), band, traces.tol)
                            .map_err(|f| refuse(None, f))?
                    }
                    ProgramTarget::Point(_)
                    | ProgramTarget::Start
                    | ProgramTarget::StartArriving => {
                        unreachable!("a step reading a trace reads one of the three forms")
                    }
                };
                Step::Line(len)
            }
            ProgramStep::ArcTo(ProgramArcData::Center {
                c,
                winding,
                target: ProgramTarget::OnTrace { face: at, crossing },
            }) => {
                let centre = Point2::new(
                    res(&c[0], crate::StepArg::CenterX)?,
                    res(&c[1], crate::StepArg::CenterY)?,
                );
                // question-mark: not-a-search — resolve_chain's steps are each read from the pen
                // the step before left.
                let (point, outward) =
                    arc_to(face(*at)?, pen.at, centre, *winding, *crossing, band)
                        .map_err(|fault| refuse(Some(*at), fault))?;
                reached = Some((*at, outward));
                Step::ArcTo(profile::ArcData::Center {
                    c: centre,
                    winding: *winding,
                    target: profile::Target::Point(point),
                })
            }
            _ => unreachable!("`pen_order` refuses a step that is no run"),
        };
        out.push(lowered);
    }
    Ok(out)
}

fn lift<T: Decide>(p: Point2<T>) -> Point3<T> {
    Point3::new(p.x, p.y, T::zero())
}

fn lift_vec<T: Decide>(v: Vec2<T>) -> Vec3<T> {
    Vec3::new(v.x, v.y, T::zero())
}

/// A pen's heading in the body's coordinates: the sketch heading,
/// checked ([`geom_core::UnitVec3::checked`]), then carried by the face's
/// rigid sketch frame ([`geom_core::UnitVec3::through_isometry`]). The
/// heading is a [`geom_core::UnitVec2`] the replay minted, so in
/// interval arithmetic it encloses a unit vector.
fn heading_in_body<T: Decide>(
    face: &TracedFace<T>,
    heading: geom_core::UnitVec2<T>,
) -> geom_core::UnitVec3<T> {
    geom_core::UnitVec3::checked(lift_vec(heading.get()))
        .through_isometry(face.sketch_to_body.linear())
        .0
}

/// The frame plane's point and normal, in the body's coordinates.
fn plane_in_body<T: Decide>(face: &TracedFace<T>) -> (Point3<T>, Vec3<T>) {
    (
        face.sketch_to_body.transform_point(Point3::origin()),
        face.sketch_to_body
            .transform_vec(Vec3::new(T::zero(), T::zero(), T::one())),
    )
}

/// A length the size of what a piece from `from` runs through: the lever
/// its decisions about `face` are read over. The farthest the face's
/// cover stands from `from`, and the frame's origin's offset from it.
///
/// # Errors
///
/// The face's refusal, where it has no cover.
fn reach_of<T: Decide>(face: &TracedFace<T>, from: Point3<T>) -> Result<T, topo::FaceUncovered> {
    let cover = face.cover.as_ref().map_err(Clone::clone)?;
    let far = cover.farthest_from(&geom::cover::Site::Point(from));
    Ok(far + (from - plane_in_body(face).0).norm())
}

/// The face's carrier, where it has a closed form.
fn carrier<T: geom_core::Real>(face: &TracedFace<T>) -> Result<&geom::Surface<T>, TraceStepFault> {
    face.surface
        .as_ref()
        .map_err(|&carrier| TraceStepFault::Carrier(TraceFault::Unsupported { carrier }))
}

/// The face's carrier and the nappe of it the face holds.
fn traced<T: geom_core::Real>(
    face: &TracedFace<T>,
) -> Result<(&geom::Surface<T>, Option<geom_brep::Nappe>), TraceStepFault> {
    let surface = carrier(face)?;
    let nappe = face.nappe.map_err(TraceStepFault::Carrier)?;
    Ok((surface, nappe))
}

/// Refuses [`TraceStepFault::NoTrace`] where the frame's plane is shown
/// to miss the face's carrier ([`kernel::plane_misses`]): what a reader
/// that read no crossing of `surface` asks, and no other, so a crossing
/// that exists is never answered by it.
fn met_by_plane<T: Decide>(
    face: &TracedFace<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<(), TraceStepFault> {
    let (point, normal) = plane_in_body(face);
    match kernel::plane_misses(surface, point, normal, band) {
        Ok(true) => Err(TraceStepFault::NoTrace),
        Ok(false) => Ok(()),
        Err(fault) => Err(TraceStepFault::Carrier(fault)),
    }
}

/// **Whether a piece's refusal is about where it meets the carrier**: a
/// graze, a piece on it, or a crossing the band or the root reading cannot
/// call. A plane that misses the carrier explains one of those, and none of
/// the others: a carrier with no closed form or no bounds, a cone's apex, a
/// circle with no frame.
fn about_the_meeting(fault: &TraceFault) -> bool {
    match fault {
        TraceFault::Grazing | TraceFault::OnCarrier | TraceFault::Unsettled(_) => true,
        // The circle's own frame is read in the band before it is read
        // against anything.
        TraceFault::Escalated(diag) => {
            diag.predicate != Some(topo::boolean::trace::TraceRead::CircleFrame.erased())
        }
        TraceFault::Unsupported { .. }
        | TraceFault::Unbounded { .. }
        | TraceFault::Apex
        | TraceFault::Frame(_) => false,
    }
}

/// A carrier's refusal along a piece: a crossing at a cone's apex is a
/// point of the trace with no tangent.
fn carrier_fault(fault: TraceFault) -> TraceStepFault {
    match fault {
        TraceFault::Apex => TraceStepFault::NoTangent,
        fault => TraceStepFault::Carrier(fault),
    }
}

/// Where the written crossing stands among `crossings`, where it is
/// among them: what a piece takes ([`kernel::ray_crossings_to`]).
fn taken<T: geom_core::Real>(
    crossing: TraceCrossing,
) -> impl Fn(&[kernel::Crossing<T>]) -> Option<usize> {
    let passage = match crossing.passage {
        TracePassage::Enter => Passage::Enter,
        TracePassage::Leave => Passage::Leave,
    };
    move |crossings: &[kernel::Crossing<T>]| {
        let nth = (crossing.nth as usize).checked_sub(1)?;
        crossings
            .iter()
            .enumerate()
            .filter(|(_, c)| c.passage == passage)
            .nth(nth)
            .map(|(at, _)| at)
    }
}

/// The written crossing among a piece's of `surface`, or how many there
/// were. Where the piece reads none, or refuses over where it meets the
/// carrier ([`about_the_meeting`]), a plane shown to miss the carrier is the
/// reason given ([`met_by_plane`]): it holds of the plane whatever the
/// piece's own reading made of its rounding.
fn pick<T: Decide>(
    face: &TracedFace<T>,
    surface: &geom::Surface<T>,
    crossings: Result<Vec<kernel::Crossing<T>>, TraceFault>,
    crossing: TraceCrossing,
    band: Band,
) -> Result<kernel::Crossing<T>, TraceStepFault> {
    let missable = match &crossings {
        Ok(found) => found.is_empty(),
        Err(fault) => about_the_meeting(fault),
    };
    if missable {
        met_by_plane(face, surface, band)?;
    }
    let crossings = crossings.map_err(carrier_fault)?;
    let passage = match crossing.passage {
        TracePassage::Enter => Passage::Enter,
        TracePassage::Leave => Passage::Leave,
    };
    let of: Vec<_> = crossings
        .into_iter()
        .filter(|c| c.passage == passage)
        .collect();
    let found = of.len();
    crossing
        .nth
        .checked_sub(1)
        .and_then(|k| of.get(k as usize).copied())
        .ok_or(TraceStepFault::NoSuchCrossing { crossing, found })
}

/// The written crossing along `heading` from `pen`: its length along the
/// heading, and the face's outward gradient there, in the body's
/// coordinates.
fn ray_to<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    face: &TracedFace<T>,
    pen: Point2<T>,
    heading: geom_core::UnitVec2<T>,
    crossing: TraceCrossing,
    band: Band,
) -> Result<kernel::Crossing<T>, TraceStepFault> {
    let (surface, nappe) = traced(face)?;
    let origin = face.sketch_to_body.transform_point(lift(pen));
    let dir = heading_in_body(face, heading);
    let crossings = kernel::ray_crossings_to(
        surface,
        geom_brep::FaceSense::of_same_sense(face.sense),
        nappe,
        &geom::Ray::new(origin, dir),
        reach_of(face, origin).map_err(TraceStepFault::Uncovered)?,
        band,
        taken(crossing),
    );
    pick(face, surface, crossings, crossing, band)
}

/// The written crossing of the arc about `centre` from `pen`, in sketch
/// coordinates, and the face's outward gradient there, in the body's.
fn arc_to<T: geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing>(
    face: &TracedFace<T>,
    pen: Point2<T>,
    centre: Point2<T>,
    winding: ArcSweep,
    crossing: TraceCrossing,
    band: Band,
) -> Result<(Point2<T>, Vec3<T>), TraceStepFault> {
    let (surface, nappe) = traced(face)?;
    let radial = pen - centre;
    let up = match winding {
        ArcSweep::Ccw => T::one(),
        ArcSweep::Cw => T::zero() - T::one(),
    };
    let map = &face.sketch_to_body;
    let circle = (
        map.transform_point(lift(centre)),
        map.transform_vec(Vec3::new(T::zero(), T::zero(), up)),
        // The seam is the radial as drawn, not its direction: the
        // kernel decides it a direction where it mints the circle's
        // frame, so a pen on the centre refuses there, and mints the
        // radius from its length after the frame.
        map.transform_vec(lift_vec(radial)),
    );
    let crossings = kernel::circle_crossings_to(
        surface,
        geom_brep::FaceSense::of_same_sense(face.sense),
        nappe,
        circle,
        band,
        taken(crossing),
    );
    let hit = pick(face, surface, crossings, crossing, band)?;
    let at = face.body_to_sketch.transform_point(hit.point);
    Ok((Point2::new(at.x, at.y), hit.outward))
}

/// The trace's tangent at a crossing, in `sense`: the face's outward
/// gradient there (the crossing's own, [`kernel::Crossing::outward`]),
/// in the sketch's plane, turned a quarter turn the sketch's way
/// (material on the left), or against it. It is not normalized:
/// `toward` reads the components' ratio and normalizes once. The
/// crossing was decided transverse to a piece in the plane, so the
/// gradient's part in the plane is not zero: a point of the trace with
/// no tangent (a node, a cone's apex, the plane tangent to the carrier)
/// refused as the piece ran onto it.
fn tangent<T: Decide>(face: &TracedFace<T>, outward: Vec3<T>, sense: TraceSense) -> Vec2<T> {
    let normal = face.body_to_sketch.transform_vec(outward);
    let with = Vec2::new(T::zero() - normal.y, normal.x);
    match sense {
        TraceSense::With => with,
        TraceSense::Against => Vec2::new(T::zero() - with.x, T::zero() - with.y),
    }
}

/// **One point of a face's trace, as a display reads it**: in the
/// sketch's coordinates, with the trace's unit tangent there, the face's
/// material on its left ([`TraceSense::With`]).
#[derive(Debug, Clone, Copy)]
pub struct TraceMark {
    /// The point.
    pub at: Point2<f64>,
    /// The unit tangent, with the trace.
    pub tangent: Vec2<f64>,
}

/// **A face's trace sampled across a window** ([`trace_marks`]): the
/// points the window's rays cross it at, and how many rays the trace
/// door refused (a ray grazing the carrier, lying on it, through a
/// cone's apex, or in the sliver band), which draw no point.
#[derive(Debug, Clone)]
pub struct TraceMarks {
    /// The points, ray by ray.
    pub marks: Vec<TraceMark>,
    /// The rays refused.
    pub refused: u32,
}

/// **`face`'s trace, sampled for display** across the square of half
/// side `half` about `centre`, in the sketch's coordinates: `rays` rays
/// along the sketch's `x` and as many along its `y`, evenly spaced
/// across the square, each read against the carrier by the door every
/// step reading a trace runs through (`topo::boolean::trace`). A
/// display's points, never a step's: nothing reads them back.
///
/// # Errors
///
/// [`TraceStepFault::Carrier`] for a carrier with no closed form or whose
/// data bounds no region, and [`TraceStepFault::Uncovered`] for a face with
/// no cover. [`TraceStepFault::NoTrace`] where no ray read a crossing of
/// the carrier and the frame's plane is shown to miss it in the session box;
/// where that is not shown, the set of marks is empty, and counts the rays
/// refused.
pub fn trace_marks(
    face: &TracedFace<f64>,
    centre: Point2<f64>,
    half: f64,
    rays: u32,
    band: Band,
) -> Result<TraceMarks, TraceStepFault> {
    let (surface, nappe) = traced(face)?;
    let mut out = TraceMarks {
        marks: Vec::new(),
        refused: 0,
    };
    let mut crossed = false;
    let span = 2.0 * half;
    for i in 0..rays {
        let across = -half + span * (f64::from(i) + 0.5) / f64::from(rays);
        for (from, heading) in [
            (
                Point2::new(centre.x - half, centre.y + across),
                geom_core::UnitVec2::exact_x(),
            ),
            (
                Point2::new(centre.x + across, centre.y - half),
                geom_core::UnitVec2::exact_y(),
            ),
        ] {
            let origin = face.sketch_to_body.transform_point(lift(from));
            let dir = heading_in_body(face, heading);
            let reach = reach_of(face, origin).map_err(TraceStepFault::Uncovered)?;
            let Ok(crossings) = kernel::ray_crossings(
                surface,
                geom_brep::FaceSense::of_same_sense(face.sense),
                nappe,
                &geom::Ray::new(origin, dir),
                reach,
                band,
            ) else {
                out.refused += 1;
                continue;
            };
            crossed |= !crossings.is_empty();
            for hit in crossings.into_iter().filter(|c| c.along <= span) {
                let at = face.body_to_sketch.transform_point(hit.point);
                let with = tangent(face, hit.outward, TraceSense::With);
                out.marks.push(TraceMark {
                    at: Point2::new(at.x, at.y),
                    tangent: with.normalize(),
                });
            }
        }
    }
    if !crossed {
        met_by_plane(face, surface, band)?;
    }
    Ok(out)
}

/// **The length along a heading to a written coordinate's line**: from a
/// pen whose own coordinate is `from`, along a unit heading whose component
/// across the line is `rate`, to the point whose coordinate is `to`. It is
/// `gap / rate`, with `gap = to - from`.
///
/// The heading is never held to be parallel to the line: what is asked is
/// whether they meet in the box. Both ends of the piece are points of one
/// body in it, so they stand no farther apart than the box's diagonal, and
/// the line is met there only where `|gap|` is at most `|rate|` over that.
/// The diagonal is the bound whatever frame the sketch is stood on, which
/// the pen's own sketch coordinates do not tell.
///
/// **The quotient's place.** The piece's end is a corner of the body, so
/// what rounding does to it is asked (the geom-core README, "Re-posing,
/// never charging"). Dividing by `rate` magnifies the rounding of the
/// coordinates and of the heading over the piece's length, so the longest of
/// these over `rate` is held to the run's rounding reach
/// ([`Tol::rounding_reach`]), as the least turn's lever is
/// ([`geom_core::RigidMotion::least_turn`]).
///
/// # Errors
///
/// [`TraceStepFault::OnCoordinate`], [`TraceStepFault::Unreached`],
/// [`TraceStepFault::Shallow`] or [`TraceStepFault::ReachUndecided`].
fn reach<T: Decide>(
    to: T,
    (from, rate): (T, T),
    band: Band,
    tol: Tol,
) -> Result<T, TraceStepFault> {
    use geom_core::k_stats::decide;
    let undecided = |e: Escalation<TraceRead>| TraceStepFault::ReachUndecided(e.erased());
    let gap = to - from;
    if decide(TraceRead::OffCoordinate, Margin::of(gap), band).map_err(undecided)? == Sign::Zero {
        return Err(TraceStepFault::OnCoordinate);
    }
    // The box's far distance from its own corner is its diagonal.
    let half = geom_core::Lever::session_box().length();
    let diagonal = geom_core::Lever::session_box_from(Point3::new(half, half, half));
    let covered = Margin::levered(rate.abs(), diagonal);
    let past = decide(
        TraceRead::PastTheBox,
        Margin::of(gap.abs() - covered.value()),
        band,
    );
    if let Ok(Sign::Positive) = past {
        return Err(TraceStepFault::Unreached);
    }
    // Met behind the pen, it is not reached, on whichever side of the edge.
    let len = gap / rate;
    let ahead = decide(TraceRead::Reaches, Margin::of(len), band);
    if let Ok(Sign::Zero | Sign::Negative) = ahead {
        return Err(TraceStepFault::Unreached);
    }
    past.map_err(undecided)?;
    ahead.map_err(undecided)?;
    let longest = to.abs().max(from.abs()).max(len);
    match decide(
        TraceRead::PlacedOnCoordinate,
        Margin::sign_of(tol.rounding_reach().at::<T>() * rate.abs() - longest),
        Band::enclosure_sign(),
    ) {
        Ok(Sign::Positive | Sign::Zero) => Ok(len),
        Ok(Sign::Negative) => Err(TraceStepFault::Shallow),
        Err(diag) => Err(undecided(diag)),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod reach_rows {
    use super::*;

    /// [`reach`] at the run's band, from the coordinate `from` to `to`.
    fn run(from: f64, to: f64, rate: f64) -> Result<f64, TraceStepFault> {
        let tol = Tol::witness();
        reach(
            to,
            (from, rate),
            Band::linear(tol).expect("the witness band"),
            tol,
        )
    }

    /// The witness tolerance's zero edge and escalation edge.
    fn edges() -> (f64, f64) {
        let band = Band::linear(Tol::witness()).expect("the witness band");
        (band.zero(), band.escalate())
    }

    fn diagonal() -> f64 {
        geom_core::tolerance::SESSION_BOX_DIAGONAL
    }

    /// **A flat heading reaches its coordinate**: 1 cm along, at a rate whose
    /// whole tilt over the piece's rise is under ε, on either side.
    #[test]
    fn a_flat_heading_reaches_its_coordinate() {
        let rate = (edges().0 / 0.02).sqrt();
        for side in [1.0, -1.0] {
            let rise = 0.01 * rate * side;
            assert!((rate * rise).abs() < edges().0 && rise.abs() > edges().1);
            let len = run(0.0, rise, rate * side).expect("the heading reaches it");
            assert!((len - 0.01).abs() < 1e-15, "{len}");
        }
    }

    /// **"Never reaches" is said only where it is shown**: the line behind
    /// the pen, or farther off than two points of the box can be. At the
    /// box's edge it is undecided, and a line parallel to the heading is met
    /// nowhere.
    #[test]
    fn unreached_is_shown_and_the_boxs_edge_is_undecided() {
        assert_eq!(run(0.0, 1.0, -0.5), Err(TraceStepFault::Unreached));
        assert_eq!(run(0.0, 1.0, 0.0), Err(TraceStepFault::Unreached));
        let edge = diagonal();
        assert_eq!(run(0.0, edge + 1.0, 1.0), Err(TraceStepFault::Unreached));
        let in_band = edge + 0.5 * (edges().0 + edges().1);
        let near = run(0.0, in_band, 1.0);
        assert!(
            matches!(near, Err(TraceStepFault::ReachUndecided(_))),
            "{near:?}"
        );
        // Behind the pen, the edge does not matter.
        assert_eq!(run(0.0, in_band, -1.0), Err(TraceStepFault::Unreached));
        assert!(run(0.0, edge - 1.0, 1.0).is_ok());
    }

    /// **A pen on the coordinate has no piece to run**, whatever the
    /// heading, and one in the band of it is undecided.
    #[test]
    fn a_pen_on_the_coordinate_refuses_as_that() {
        for rate in [1.0, 0.5, 0.0] {
            assert_eq!(run(1.0, 1.0, rate), Err(TraceStepFault::OnCoordinate));
            let near = run(0.0, 0.5 * (edges().0 + edges().1), rate);
            assert!(
                matches!(near, Err(TraceStepFault::ReachUndecided(_))),
                "{near:?}"
            );
        }
    }

    /// **A place that rounding moves past ε is refused**: the piece's
    /// length over the rate, or a coordinate far from the sketch's origin
    /// over it, past the run's rounding reach.
    #[test]
    fn a_place_past_the_rounding_reach_is_refused() {
        let reach = Tol::witness().rounding_reach().get();
        let len = 1000.0;
        for (over, built) in [(2.0, false), (0.5, true)] {
            let rate = len / (over * reach);
            assert_eq!(run(0.0, len * rate, rate).is_ok(), built, "{over}");
            let far = run(len, len + 100.0 * rate, rate);
            assert_eq!(far.is_ok(), built, "{over}: {far:?}");
            if !built {
                assert_eq!(run(0.0, len * rate, rate), Err(TraceStepFault::Shallow));
                assert_eq!(far, Err(TraceStepFault::Shallow));
            }
        }
    }
}
