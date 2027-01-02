//! **The pose evaluator** (D10; FORK-S3P, FORK-1b): every pose a node
//! reads, bound at its reader at the lane scalar.
//!
//! A pose's value can depend on built geometry (a face read as a plane
//! reads a `Face`), so a pose definition is evaluated when its reader
//! is, after every operation it reaches ([`crate::Doc::read_ports`] puts
//! them upstream of the reader). One door, [`eval_pose`], answers an
//! operation's pose output (the axis a revolve or a screw turns about) and a pose
//! definition alike; a definition reading another pose reads it through
//! the same door.
//!
//! Every read off geometry copies a stored fact out — a carrier's tag,
//! its distinguished point, its axis, a face's sense — and decides
//! nothing. The constructions decide one length each, under the pose
//! direction funnel (`topo::PoseQueryRead::UnitNorm`), and refuse its zero as their
//! degenerate case ([`PoseConstruction`]).

use geom_brep::OutwardNormal;
use geom_core::{Decide, Point2, Point3, RigidMotion, Tol, UnitVec3, UnitVec3Error, Vec3};

use super::{
    AXIS_DIRECTION_ROLE, DirectionRefusal, PLANE_NORMAL_ROLE, View, band, frame_axes,
    pose_direction_escalated, pose_unit, refusal, select_one, slots, value_as,
};
use crate::eval::{Frame, NodeErrorKind, ValuePayload};
use crate::expr::{VarEnv, eval_var};
use crate::mate::PoseSymmetry;
use crate::names;
use crate::node::{Node, SlotId};
use crate::pose::{
    AxisLine, Carrier, CutOf, FlagLine, PoseConstruction, PoseDef, PoseRead, PoseReadFault,
    PoseValue, RoleRead,
};
use crate::program::ProfileProgram;
use crate::var::{VarDef, VarId, VarKind};
use crate::{OperandSlot, VarKind as K};

/// The role word a construction's direction is decided under.
const POSE_DIRECTION_ROLE: &str = "pose direction";

/// The role word a carried pose's direction is normalized under, once
/// its copy's motion has turned it.
const CARRIED_DIRECTION_ROLE: &str = "carried pose direction";

/// **`value` as a copy at `motion` carries it** ([`PoseDef::Carried`]):
/// its points mapped, its directions turned and normalized again.
fn carried<T: Decide>(
    value: PoseValue<T>,
    motion: &geom_core::RigidMotion<T>,
    b: geom_core::Band,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let turn = |dir: UnitVec3<T>| {
        pose_unit(motion.transform_vec(dir.get()), CARRIED_DIRECTION_ROLE, b)
            .map_err(DirectionRefusal::node_error)
    };
    Ok(match value {
        PoseValue::Point { position } => PoseValue::Point {
            position: motion.transform_point(position),
        },
        PoseValue::Direction { dir } => PoseValue::Direction { dir: turn(dir)? },
        PoseValue::Axis(line) => {
            PoseValue::axis_through(motion.transform_point(line.foot()), turn(line.dir())?)
        }
        // `p · n = c` carried to `x = R p + t` is `x · R n = c + t · R n`.
        PoseValue::Plane { normal, offset } => {
            let normal = turn(normal)?;
            PoseValue::Plane {
                normal,
                offset: offset + (motion.origin() - Point3::origin()).dot(normal.get()),
            }
        }
        PoseValue::Pivot { point, dir } => PoseValue::Pivot {
            point: motion.transform_point(point),
            dir: turn(dir)?,
        },
        PoseValue::Flag(flag) => flag_along(
            carried_frame(flag.frame(), motion, b)?,
            turn(flag.line().dir())?,
        )?,
        PoseValue::Frame(f) => PoseValue::Frame(carried_frame(f, motion, b)?),
    })
}

/// A frame as a copy at `motion` carries it ([`carried`]).
fn carried_frame<T: Decide>(
    f: RigidMotion<T>,
    motion: &RigidMotion<T>,
    b: geom_core::Band,
) -> Result<RigidMotion<T>, NodeErrorKind> {
    frame_axes(
        motion.transform_point(f.origin()),
        motion.transform_vec(f.linear().c0),
        motion.transform_vec(f.linear().c1),
        b,
    )
    .map_err(DirectionRefusal::node_error)
}

/// The flag the frame `at` gives, its line along `dir`
/// ([`FlagLine::along`]).
fn flag_along<T: Decide>(
    at: RigidMotion<T>,
    dir: UnitVec3<T>,
) -> Result<PoseValue<T>, NodeErrorKind> {
    FlagLine::along(at, dir)
        .map(PoseValue::Flag)
        .map_err(NodeErrorKind::Motion)
}

/// The flag the frame `at` gives ([`FlagLine::through`]).
fn flag_at<T: Decide>(at: RigidMotion<T>) -> Result<PoseValue<T>, NodeErrorKind> {
    FlagLine::through(at)
        .map(PoseValue::Flag)
        .map_err(NodeErrorKind::Motion)
}

/// **A pose in the coordinates of a frame** (D10 `[placement.frame]`):
/// one read off a body is in that body's, and a definition computes in
/// its first read's frame, reading every other through `relative`, as
/// an operation reads its operands.
#[derive(Clone)]
pub(crate) struct Posed<T: Decide> {
    value: PoseValue<T>,
    frame: Frame<T>,
}

impl<T: Decide> Posed<T> {
    /// **The pose in `into`'s coordinates**: itself where the two are one
    /// frame, else moved once by the relative map.
    ///
    /// # Errors
    ///
    /// The relative map's overflow; the direction door's refusal of a
    /// moved direction.
    pub(crate) fn read_into(
        self,
        into: &Frame<T>,
        b: geom_core::Band,
    ) -> Result<PoseValue<T>, NodeErrorKind> {
        match into.relative(&self.frame).map_err(NodeErrorKind::Motion)? {
            None => Ok(self.value),
            Some(map) => carried(self.value, &map, b),
        }
    }

    /// **The pose in its space's coordinates**: what a mate equates, and
    /// what a report reads.
    ///
    /// # Errors
    ///
    /// As [`Self::read_into`].
    pub(crate) fn in_its_space(self, b: geom_core::Band) -> Result<PoseValue<T>, NodeErrorKind> {
        self.read_into(&Frame::Own, b)
    }

    /// The same pose read through `role`, in the same frame.
    fn through(self, role: Option<crate::pose::PoseRole>) -> Self {
        Self {
            value: through(self.value, role),
            frame: self.frame,
        }
    }
}

/// **The pose the node reads at `slot`, evaluated** at the lane
/// scalar, in its space's coordinates ([`Posed::in_its_space`]).
///
/// # Errors
///
/// As [`eval_posed`].
pub(crate) fn eval_pose<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: OperandSlot,
    read: RoleRead<VarId>,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<PoseValue<T>, NodeErrorKind> {
    eval_posed(doc, results, slot, read, env, tol)?.in_its_space(band(tol)?)
}

/// **The pose the node reads at `slot`, evaluated** at the lane
/// scalar: an operation's pose output read off its value, or a pose
/// definition bound here, read through its role where it carries one,
/// in the frame it computed in. Its symmetry is its kind's (the door
/// asserts the two tables agree).
///
/// # Errors
///
/// The read unresolved or of no pose; a pose read off geometry that
/// finds none ([`NodeErrorKind::PoseRead`]); a construction's
/// degenerate case ([`NodeErrorKind::PoseDegenerate`]); a direction the
/// direction door refuses; a scalar that does not evaluate.
pub(crate) fn eval_posed<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: OperandSlot,
    read: RoleRead<VarId>,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<Posed<T>, NodeErrorKind> {
    let admits = read.admits(slot.kind());
    let value = eval_pose_as(doc, results, slot, admits, read.read, env, tol)?;
    Ok(value.through(read.role))
}

/// **The frame a profile drawn on `read` stands in**, as its frame seat
/// reads it: a face's chart read bare, undecided, its plane read as a
/// placement's target reads it; any other frame pose bound as
/// [`eval_pose`] binds it, which refuses a chart read inside it.
///
/// # Errors
///
/// As [`eval_pose`].
pub(crate) fn on_frame<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    read: VarId,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<super::trace::OnFrame<T>, NodeErrorKind> {
    use super::trace::{DrawnFrame, OnFrame};
    let slot = OperandSlot::Frame;
    let Some(VarDef::Pose(PoseDef::FaceChart {
        face,
        orient,
        spin,
        slides: [a, c],
    })) = doc.var(read).map(crate::Var::def)
    else {
        let whole = RoleRead { read, role: None };
        let PoseValue::Frame(frame) = eval_pose(doc, results, slot, whole, env, tol)? else {
            unreachable!("the frame seat admits a frame alone")
        };
        return Ok(OnFrame::Drawn(DrawnFrame::Posed(
            std::sync::Arc::new(frame),
            datum_charts(doc, results, whole).into(),
        )));
    };
    let scalar = |var: VarId, dim| {
        eval_var(var, dim, env).map_err(|source| NodeErrorKind::PoseScalar { var, source })
    };
    let b = band(tol)?;
    let to = read_off(doc, (results, env), slot, *face, K::Plane, b)?.in_its_space(b)?;
    let spin = (
        scalar(*spin, crate::expr::Dimension::Angle)?,
        env.turns.get(spin).copied(),
    );
    let slides = [
        scalar(*a, crate::expr::Dimension::Length)?,
        scalar(*c, crate::expr::Dimension::Length)?,
    ];
    Ok(OnFrame::Chart(crate::mate::value::FaceChart::new(
        to, *orient, spin, slides,
    )))
}

/// **The datum a frame read is**, where it reads one datum's frame
/// plainly: the datum whose placement stands what is drawn on it.
/// `None` for a face's chart or a frame built from poses.
pub(crate) fn frame_datum(
    doc: &crate::doc::Doc<ProfileProgram>,
    read: VarId,
) -> Option<crate::RecipeNodeId> {
    match doc.var(read).map(crate::Var::def) {
        Some(VarDef::Output { node, port: 0 })
            if matches!(doc.node(*node), Some(Node::Datum { .. })) =>
        {
            Some(*node)
        }
        _ => None,
    }
}

/// **The datums' charts `read` holds** (D10 `[placement.datums]`), for
/// the reader that carries it to decide: those of each datum it reads,
/// plainly, through a role or inside a definition, each once
/// ([`crate::mate::value::distinct`]). A read of a datum's `z` axis,
/// `xy` plane or origin uses its own turn at its origin; every other read
/// of it, through its roll, at the reader's own points
/// ([`crate::mate::DatumFrame::read`]). Inside a definition, a spin's
/// axis levers the turn twice (a spin about a tilted line moves a point
/// by up to twice its offset times the tilt), and a carried pose holds
/// the datum's origin where its copy carries it. A read that evaluated
/// has its datum's value, and its copies' motion, in `results`.
pub(crate) fn datum_charts<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    read: RoleRead<VarId>,
) -> Vec<crate::mate::value::Pending<T>> {
    use crate::pose::PoseRole;
    let evaluated = "a read that evaluated reads its datum's frame and its copies' motion";
    match doc.var(read.read).map(crate::Var::def) {
        Some(VarDef::Output { node, port: 0 })
            if matches!(doc.node(*node), Some(Node::Datum { .. })) =>
        {
            let Ok(ValuePayload::Datum(datum)) =
                value_as(results, *node, super::super::phrase::FRAME_POSE).map(|v| &v.payload)
            else {
                unreachable!("{evaluated}")
            };
            let at_origin = matches!(
                read.role,
                Some(PoseRole::Z | PoseRole::Xy | PoseRole::Origin)
            );
            datum.read(at_origin)
        }
        Some(VarDef::Pose(def)) => {
            let carried = match def {
                PoseDef::Carried { copy, .. } => {
                    let placement = super::super::read_at(doc, OperandSlot::Frame, *copy)
                        .unwrap_or_else(|_| unreachable!("{evaluated}"));
                    // A family of placements carries no one motion
                    // (`View::stands_as_family`); in a member's view the placement
                    // is that member's, with its motion.
                    if results.stands_as_family(placement) {
                        None
                    } else {
                        value_as(results, placement, super::super::family::BODY)
                            .unwrap_or_else(|_| unreachable!("{evaluated}"))
                            .motion
                    }
                }
                _ => None,
            };
            let spun = matches!(def, PoseDef::Spin { .. });
            let charts = def
                .reads()
                .into_iter()
                .flat_map(|(which, &inner, role, _)| {
                    datum_charts(doc, results, RoleRead { read: inner, role })
                        .into_iter()
                        .map(move |chart| match spun && which == PoseRead::About {
                            true => chart.doubled(),
                            false => chart,
                        })
                })
                .map(|chart| match &carried {
                    Some(motion) => chart.moved(motion),
                    None => chart,
                })
                .collect();
            crate::mate::value::distinct(charts)
        }
        _ => Vec::new(),
    }
}

/// How far across an axis what ends a turn runs ([`turned_across`]).
#[derive(Clone, Copy)]
pub(crate) struct Across<T> {
    /// The sine, or the product of the sines of turns read each off the one
    /// before.
    pub(crate) sine: T,
    /// Of how many turns in a row.
    pub(crate) turns: usize,
}

/// **How far across its axis each direction runs that ends a turn of
/// `read`**, the sine of the angle between them ([`CutOf::is_by_a_direction`]):
/// of each such cut that `read` reaches, but through the axis alone, which
/// the direction does not move. The turn is a quotient by it, so whoever
/// carries something by the turn asks whether it is large enough for what
/// it carries ([`crate::mate::solve::holds_its_turn`]).
///
/// Where the axis or the direction is itself read off such a turn, what
/// rounding left of that is divided again, so it is the product of the two
/// sines ([`Across::turns`]).
///
/// # Errors
///
/// As [`eval_pose`], of a read that has evaluated.
pub(crate) fn turned_across<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: OperandSlot,
    read: RoleRead<VarId>,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<Vec<Across<T>>, NodeErrorKind> {
    use crate::pose::PoseRole;
    let Some(def) = doc.var(read.read).and_then(|held| held.def().pose()) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    if let PoseDef::Cut { pose, by } = def
        && let Some(kinds) =
            crate::mate::side_kind(doc, *pose).zip(crate::mate::side_kind(doc, *by))
        && crate::pose::cut_of(kinds.0, kinds.1).is_some_and(CutOf::is_by_a_direction)
    {
        let reached = |read: &RoleRead<VarId>| turned_across(doc, results, slot, *read, env, tol);
        let behind = reached(pose)?;
        if matches!(
            read.role,
            Some(PoseRole::Line | PoseRole::Z | PoseRole::Origin)
        ) {
            return Ok(behind);
        }
        let evaluated = |read: &RoleRead<VarId>| {
            let admits =
                crate::SlotKind::Is(doc.var(read.read).map_or(K::Scalar, crate::Var::kind));
            Ok::<_, NodeErrorKind>(
                eval_pose_as(doc, results, slot, admits, read.read, env, tol)?.through(read.role),
            )
        };
        let held = evaluated(pose)?;
        let by_value = evaluated(by)?.read_into(&held.frame, band(tol)?)?;
        let axis = match held.value {
            PoseValue::Axis(line) => line.dir(),
            PoseValue::Pivot { dir, .. } => dir,
            _ => unreachable!("the table takes an axis or a pivot with a direction"),
        };
        let PoseValue::Direction { dir } = by_value else {
            unreachable!("the table takes an axis or a pivot with a direction")
        };
        let sine = axis.get().cross(dir.get()).norm();
        out.push(Across { sine, turns: 1 });
        let behind = behind.into_iter().chain(reached(by)?);
        out.extend(behind.map(|before| Across {
            sine: before.sine * sine,
            turns: before.turns + 1,
        }));
        return Ok(out);
    }
    for (_, &inner, role, _) in def.reads() {
        let inner = RoleRead { read: inner, role };
        out.extend(turned_across(doc, results, slot, inner, env, tol)?);
    }
    Ok(out)
}

/// **A pose read bound against an evaluation's results**, with no
/// reader seat: what a report over the document's pose variables reads
/// ([`crate::mate::unobservable()`]). Its refusals name no seat a reader
/// holds, so it is for reports, never for an op.
pub(crate) fn read_pose<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    read: RoleRead<VarId>,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let admits = crate::SlotKind::Pose(crate::pose::PoseAdmits::Any);
    let value = eval_pose_as(
        doc,
        results,
        OperandSlot::Frame,
        admits,
        read.read,
        env,
        tol,
    )?
    .in_its_space(band(tol)?)?;
    Ok(match read.role {
        None => value,
        Some(role) => role.read(&value).ok_or(NodeErrorKind::UnresolvedRead {
            slot: OperandSlot::Frame,
            var: read.read,
        })?,
    })
}

/// `value` read through `role`, or itself for a plain read.
fn through<T: Decide>(value: PoseValue<T>, role: Option<crate::pose::PoseRole>) -> PoseValue<T> {
    match role {
        None => value,
        Some(role) => role.read(&value).unwrap_or_else(|| {
            unreachable!(
                "the door admits a role its pose offers alone: {role} of {}",
                value.kind()
            )
        }),
    }
}

/// [`eval_pose`] for a read admitting `admits`: the reader's seat's
/// kind at the top, a read's own kind inside a definition, where the
/// door checked it against what the definition admits there.
fn eval_pose_as<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: OperandSlot,
    admits: crate::SlotKind,
    var: VarId,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<Posed<T>, NodeErrorKind> {
    let Some(held) = doc.var(var) else {
        return Err(NodeErrorKind::UnresolvedRead { slot, var });
    };
    let value = match held.def() {
        VarDef::Output { node, port } => output(doc, results, admits, *node, *port, env, tol)?,
        VarDef::Pose(def) => definition(doc, results, slot, def, env, tol)?,
        VarDef::Free(_)
        | VarDef::Defined(_)
        | VarDef::Pose2(_)
        | VarDef::Select(_)
        | VarDef::Pick(_)
        | VarDef::Source(_)
        | VarDef::Threads(_)
        | VarDef::Size(_)
        | VarDef::Index(_)
        | VarDef::Text(_)
        | VarDef::Font(_) => {
            return Err(NodeErrorKind::UnresolvedRead { slot, var });
        }
    };
    debug_assert_eq!(
        Some(value.value.symmetry().family()),
        held.kind().symmetry(),
        "a pose value's subgroup is its kind's"
    );
    Ok(value)
}

/// **An operation's pose output**: the axis a revolve or a screw turns its
/// section about, lifted out of the section's plane, or a datum's frame.
fn output<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    admits: crate::SlotKind,
    node: crate::RecipeNodeId,
    port: u8,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<Posed<T>, NodeErrorKind> {
    let value = value_as(results, node, super::super::family::BODY)?;
    if let Some(turning) = doc.node(node)
        && turning.axis_port() == Some(port)
        && let Some((seat, &section)) = turning.axis_section()
    {
        return turned_about(doc, results, turning, (seat, section), env, tol);
    }
    match (&value.payload, doc.node(node)) {
        // A datum's frame: its target's axes where its bundle placed them.
        (ValuePayload::Datum(datum), Some(Node::Datum { .. })) if port == 0 => Ok(Posed {
            value: PoseValue::Frame(*datum.frame()),
            frame: Frame::Own,
        }),
        // A read the door would have refused, in a document built past
        // it: the pose the seat asks for, in the operand door's words.
        _ => {
            use super::super::phrase;
            let expected = match admits {
                crate::SlotKind::Is(K::Axis) => phrase::AXIS_POSE,
                crate::SlotKind::Is(K::Plane) => phrase::PLANE_POSE,
                crate::SlotKind::Is(K::Frame) => phrase::FRAME_POSE,
                _ => super::super::family::POSE,
            };
            Err(super::wrong_operand(value, node, expected))
        }
    }
}

/// **The axis that `node` turns its section about**, `section` read at
/// `seat` ([`Node::axis_section`]), lifted out of the section's plane.
fn turned_about<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    node: &Node<ProfileProgram>,
    (seat, section): (OperandSlot, VarId),
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<Posed<T>, NodeErrorKind> {
    let at = super::super::read_at(doc, seat, section)?;
    let (plane, frame) = match seat {
        // An outline is drawn in the screw's own coordinates.
        OperandSlot::Outline => (profile::SketchPlane::xy(), Frame::Own),
        _ => {
            let ValuePayload::Profile(drawn) =
                &value_as(results, at, super::super::family::PROFILE)?.payload
            else {
                return Err(NodeErrorKind::MissingInput { input: at });
            };
            // In the body's own coordinates, the ones its profile is
            // drawn in, whatever frame the body was then read into:
            // the frame the profile is drawn on, where it is drawn on
            // one.
            let frame = drawn.frame.as_ref();
            (
                *drawn.validated.plane(),
                frame.map_or(Frame::Own, |d| d.frame().clone()),
            )
        }
    };
    let vals = slots::eval_slots(doc, node, env)
        .map_err(|(slot, source)| NodeErrorKind::Expr { slot, source })?;
    let Some(&line) = node.turned_line() else {
        // A screw across its section turns about the section's
        // normal, through the point it is written with.
        let at = Point2::new(
            super::slot_scalar(&vals, SlotId::AcrossX),
            super::slot_scalar(&vals, SlotId::AcrossY),
        );
        return Ok(Posed {
            value: PoseValue::axis_through(plane.to_world(at), plane.normal()),
            frame,
        });
    };
    let sweep::RevolveAxis { origin, dir } = super::turned_axis(doc, line, results, &vals)?;
    // The sweep's own arithmetic (`sweep::revolve`'s authored
    // axis frame): the origin placed as a point, the direction
    // decided in the sketch and turned by the plane's frame, so
    // the line this port answers, heading included, is the axis
    // the body's walls carry, whichever side of it the section lies
    // on.
    let sketch = pose_unit(
        Vec3::new(dir.x, dir.y, T::zero()),
        AXIS_DIRECTION_ROLE,
        band(tol)?,
    )
    .map_err(DirectionRefusal::node_error)?;
    Ok(Posed {
        value: PoseValue::axis_through(plane.to_world(origin), plane.frame().turn(sketch)),
        frame,
    })
}

/// **A pose definition, bound** at the lane scalar.
fn definition<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    results: &View<'_, T>,
    slot: OperandSlot,
    def: &PoseDef,
    env: &VarEnv<T>,
    tol: Tol,
) -> Result<Posed<T>, NodeErrorKind> {
    // A read inside the definition admits its own kind: the door checked
    // it against what the definition reads there.
    let pose = |read: &RoleRead<VarId>| {
        let admits = crate::SlotKind::Is(doc.var(read.read).map_or(K::Scalar, crate::Var::kind));
        let value = eval_pose_as(doc, results, slot, admits, read.read, env, tol)?;
        Ok::<_, NodeErrorKind>(value.through(read.role))
    };
    let scalar = |var: VarId, dim| {
        eval_var(var, dim, env).map_err(|source| NodeErrorKind::PoseScalar { var, source })
    };
    let b = band(tol)?;
    // A definition computes in its first read's frame and reads every
    // other into it.
    let in_frame = |frame: Frame<T>, value| Posed { value, frame };
    Ok(match def {
        PoseDef::Plane { face } => read_off(doc, (results, env), slot, *face, K::Plane, b)?,
        PoseDef::Axis { of } => read_off(doc, (results, env), slot, *of, K::Axis, b)?,
        PoseDef::Point { of } => read_off(doc, (results, env), slot, *of, K::Point, b)?,
        PoseDef::Pivot { of } => read_off(doc, (results, env), slot, *of, K::Pivot, b)?,
        PoseDef::Flag { face, edge } => {
            let read = (K::Flag, PoseRead::Edge);
            off_a_face(doc, (results, env), slot, (*face, *edge), read, b)?
        }
        PoseDef::PivotAt { face, vertex } => {
            let read = (K::Pivot, PoseRead::Vertex);
            off_a_face(doc, (results, env), slot, (*face, *vertex), read, b)?
        }
        // Positions moved along the direction, directions kept.
        PoseDef::Slide {
            pose: read,
            along,
            by,
        } => {
            let first = pose(read)?;
            let Some(dir) = pose(along)?.read_into(&first.frame, b)?.heading() else {
                unreachable!("the door admits a direction or an axis alone at a slide's direction")
            };
            let by = scalar(*by, crate::expr::Dimension::Length)?;
            in_frame(first.frame, slide(first.value, dir, by)?)
        }
        // The pose turned about the line by the right-hand rule: a rigid
        // motion, so each direction is the motion's turn of a unit one.
        PoseDef::Spin {
            pose: read,
            about,
            by,
        } => {
            let first = pose(read)?;
            let PoseValue::Axis(about) = pose(about)?.read_into(&first.frame, b)? else {
                unreachable!("the door admits an axis alone at a spin's axis")
            };
            let angle = crate::expr::eval_angle(*by, env)
                .map_err(|source| NodeErrorKind::PoseScalar { var: *by, source })?;
            in_frame(
                first.frame,
                spin(first.value, about.foot(), about.dir(), angle)?,
            )
        }
        PoseDef::Through { axis, point } => {
            let first = pose(axis)?;
            let (PoseValue::Axis(axis), PoseValue::Point { position }) =
                (first.value, pose(point)?.read_into(&first.frame, b)?)
            else {
                unreachable!("the door admits an axis and a point at a frame through them")
            };
            let (foot, dir) = (axis.foot(), axis.dir());
            let at = axis.foot_of(position);
            in_frame(
                first.frame,
                RigidMotion::from_aim_and_reference(
                    at,
                    dir,
                    position - foot,
                    topo::PoseQueryRead::UnitNorm,
                    b,
                )
                .map(PoseValue::Frame)
                .map_err(|e| degenerate(e.error, PoseConstruction::Through))?,
            )
        }
        PoseDef::Cut { pose: cut, by } => {
            let held = pose(cut)?;
            let frame = held.frame;
            let (held, cutter) = (held.value, pose(by)?.read_into(&frame, b)?);
            let Some(which) = crate::pose::cut_of(held.kind(), cutter.kind()) else {
                unreachable!("the door admits a pair that makes a cut alone")
            };
            let refused = PoseConstruction::Cut { cut: which };
            // The kinds are `which`'s, which the table read off them.
            let unread = || -> ! { unreachable!("a cut's two kinds are the table's") };
            let plane = |value: &PoseValue<T>| match *value {
                PoseValue::Plane { normal, offset } => (normal, offset),
                _ => unread(),
            };
            let axis = |value: &PoseValue<T>| match *value {
                PoseValue::Axis(line) => line,
                _ => unread(),
            };
            let cross = |line: &AxisLine<T>, (normal, offset)| {
                crossing(line, normal, offset, b).map_err(|e| degenerate(e, refused.clone()))
            };
            let value = match which {
                CutOf::PlaneByPlane => {
                    let (first, second) = (plane(&held), plane(&cutter));
                    let line = meeting_line(first, second, refused, b, || {
                        let Some(line) = crate::coincide::meet_by_construction(doc, *cut, *by, tol)
                        else {
                            return Ok(None);
                        };
                        let PoseValue::Axis(line) = pose(&line)?.read_into(&frame, b)? else {
                            unreachable!("a meet is an axis")
                        };
                        Ok(Some(line))
                    })?;
                    flag_of_a_cut(first.0, line, b)?
                }
                CutOf::PlaneByAxis => {
                    let held = plane(&held);
                    PoseValue::Pivot {
                        point: cross(&axis(&cutter), held)?,
                        dir: held.0,
                    }
                }
                CutOf::AxisByPlane => {
                    let held = axis(&held);
                    PoseValue::Pivot {
                        point: cross(&held, plane(&cutter))?,
                        dir: held.dir(),
                    }
                }
                CutOf::FlagByPlane => {
                    let PoseValue::Flag(flag) = held else {
                        unread()
                    };
                    let at = cross(&flag.line(), plane(&cutter))?;
                    let at = flag.frame().standing_at(at);
                    PoseValue::Frame(at.map_err(NodeErrorKind::Motion)?)
                }
                CutOf::FlagByAxis => {
                    let PoseValue::Flag(flag) = held else {
                        unread()
                    };
                    let at = nearest_the(&axis(&cutter), &flag.line(), b)
                        .map_err(|e| degenerate(e, refused.clone()))?;
                    let at = flag.frame().standing_at(at);
                    PoseValue::Frame(at.map_err(NodeErrorKind::Motion)?)
                }
                CutOf::AxisByDirection => {
                    let line = axis(&held);
                    let towards = towards(line.foot(), line.dir(), &cutter, refused, b)?;
                    // The line along `u` and the plane facing the direction's
                    // part across it, so the side is `w × u`.
                    let at = towards
                        .with_signed_axes((2, false), (1, true))
                        .unwrap_or_else(|| unreachable!("a frame's z and y are two axes"));
                    PoseValue::Flag(FlagLine::on_its_foot(at, line.dir()))
                }
                CutOf::PivotByDirection => {
                    let PoseValue::Pivot { point, dir } = held else {
                        unread()
                    };
                    PoseValue::Frame(towards(point, dir, &cutter, refused, b)?)
                }
            };
            in_frame(frame, value)
        }
        PoseDef::Flip { pose: read } => {
            let first = pose(read)?;
            in_frame(first.frame, flip(first.value, b)?)
        }
        // A face's chart is read in a profile's frame seat alone
        // (`on_frame`), where what stands in it is carried over its own
        // reach; read anywhere else it would carry geometry unlevered.
        PoseDef::FaceChart { .. } => {
            return Err(NodeErrorKind::PoseDegenerate {
                construction: PoseConstruction::FaceChartUnseated,
            });
        }
        // The pose as its copy carries it: its frame moved by the motion
        // the copy's placement solved to, the pose itself unchanged.
        PoseDef::Carried { copy, pose: read } => {
            let placement = super::super::read_at(doc, slot, *copy)?;
            let value = pose(read)?;
            match value_as(results, placement, super::super::family::BODY)?.motion {
                None => value,
                Some(motion) => Posed {
                    frame: value.frame.moved(&motion).map_err(NodeErrorKind::Motion)?,
                    value: value.value,
                },
            }
        }
    })
}

/// **The point `line` crosses the plane `p · normal = offset` at**, on the
/// line. The two cross where the line's direction has a length along the
/// normal: the sine of the angle between line and plane, decided as the
/// length of the cross of two normals is where two planes meet.
///
/// # Errors
///
/// That length's zero, where the line runs along the plane, or its
/// escalation.
fn crossing<T: Decide>(
    line: &AxisLine<T>,
    normal: UnitVec3<T>,
    offset: T,
    b: geom_core::Band,
) -> Result<Point3<T>, UnitVec3Error> {
    let (n, d) = (normal.get(), line.dir().get());
    let climb = d.dot(n);
    UnitVec3::new(n * climb, topo::PoseQueryRead::UnitNorm, b)?;
    let foot = line.foot();
    Ok(foot + d * ((offset - (foot - Point3::origin()).dot(n)) / climb))
}

/// **The frame at `origin` with `axis` for its `z` and the part of the
/// direction `by` across it for its `x`**. That part has a length where the
/// direction does not run along the axis: the sine of the angle between
/// them, decided as every pose direction's is. How far off the axis is far
/// enough for what the frame carries is asked where it is carried
/// ([`turned_across`]).
///
/// # Errors
///
/// That length's zero, as `refused`, or its escalation.
fn towards<T: Decide>(
    origin: Point3<T>,
    axis: UnitVec3<T>,
    by: &PoseValue<T>,
    refused: PoseConstruction,
    b: geom_core::Band,
) -> Result<RigidMotion<T>, NodeErrorKind> {
    let PoseValue::Direction { dir } = *by else {
        unreachable!("the table takes an axis or a pivot with a direction")
    };
    RigidMotion::from_aim_and_reference(origin, axis, dir.get(), topo::PoseQueryRead::UnitNorm, b)
        .map_err(|e| degenerate(e.error, refused))
}

/// **The point of `line` nearest the axis `to`**. There is one where the two
/// are not parallel: the sine of the angle between them, the length of the
/// cross of their directions, decided as it is where two planes meet.
///
/// # Errors
///
/// That length's zero, or its escalation.
fn nearest_the<T: Decide>(
    to: &AxisLine<T>,
    line: &AxisLine<T>,
    b: geom_core::Band,
) -> Result<Point3<T>, UnitVec3Error> {
    let (d, e) = (line.dir().get(), to.dir().get());
    let across = d.cross(e);
    UnitVec3::new(across, topo::PoseQueryRead::UnitNorm, b)?;
    let along = (to.foot() - line.foot()).cross(e).dot(across) / across.norm_squared();
    Ok(line.foot() + d * along)
}

/// **The line two planes meet in**, each its normal and its offset, along
/// `na × nb`. `claimed` answers a line both planes hold by construction,
/// which is then the meet, a claim: its point nearest the origin, the
/// representative the solve defines, with no division by the planes'
/// angle. The direction is the solve's, so the planes are decided apart
/// exactly as the solve decides them and the meet keeps the sense the
/// cross gives it. The claimed line's own direction is the same line's,
/// and that the two agree up to sense is not checked here.
///
/// # Errors
///
/// [`NodeErrorKind::PoseDegenerate`] for parallel planes, and `claimed`'s.
fn meeting_line<T: crate::mate::SolveScalar>(
    (na, ca): (UnitVec3<T>, T),
    (nb, cb): (UnitVec3<T>, T),
    construction: PoseConstruction,
    band: geom_core::Band,
    claimed: impl FnOnce() -> Result<Option<AxisLine<T>>, NodeErrorKind>,
) -> Result<AxisLine<T>, NodeErrorKind> {
    let d = na.get().cross(nb.get());
    let dir = UnitVec3::new(d, topo::PoseQueryRead::UnitNorm, band)
        .map_err(|e| degenerate(e, construction))?;
    let foot = match claimed()? {
        Some(line) => line.foot_of(Point3::origin()),
        // The line's point nearest the origin, in closed form:
        // `(ca (nb × d) + cb (d × na)) / |d|²` lies on both planes
        // (`na · (nb × d) = nb · (d × na) = |d|²`) and is perpendicular to
        // `d`; `|d|` is decided nonzero above.
        None => {
            Point3::origin() + (nb.get().cross(d) * ca + d.cross(na.get()) * cb) / d.norm_squared()
        }
    };
    Ok(AxisLine::through(foot, dir))
}

/// **The flag of a plane with `normal` cut by another**, `line` the line
/// the two meet in. The line runs along `na × nb`, so the direction in the
/// cut plane on its left, `na × (na × nb)`, points against the cutting
/// plane's normal: the side behind it.
fn flag_of_a_cut<T: crate::mate::SolveScalar>(
    normal: UnitVec3<T>,
    line: AxisLine<T>,
    band: geom_core::Band,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let at = RigidMotion::from_aim_and_reference(
        line.foot(),
        normal,
        line.dir().get(),
        topo::PoseQueryRead::UnitNorm,
        band,
    )
    .map_err(|e| {
        let cut = crate::pose::CutOf::PlaneByPlane;
        degenerate(e.error, PoseConstruction::Cut { cut })
    })?
    .standing_at(line.foot())
    .map_err(NodeErrorKind::Motion)?;
    Ok(PoseValue::Flag(FlagLine::on_its_foot(at, line.dir())))
}

/// **A pose slid along `dir` by `by`**: its position moved, its
/// directions kept. A direction has no position and is no slide's.
///
/// # Errors
///
/// [`NodeErrorKind::Motion`] where a frame's translation is no motion.
pub(crate) fn slide<T: Decide>(
    value: PoseValue<T>,
    dir: UnitVec3<T>,
    by: T,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let step = dir.get() * by;
    let moved = |f| {
        RigidMotion::translation(step)
            .and_then(|t| t.compose(f))
            .map_err(NodeErrorKind::Motion)
    };
    Ok(match value {
        PoseValue::Point { position } => PoseValue::Point {
            position: position + step,
        },
        PoseValue::Axis(line) => PoseValue::axis_through(line.foot() + step, line.dir()),
        PoseValue::Plane { normal, offset } => PoseValue::Plane {
            normal,
            offset: offset + by * dir.get().dot(normal.get()),
        },
        PoseValue::Pivot { point, dir } => PoseValue::Pivot {
            point: point + step,
            dir,
        },
        PoseValue::Flag(flag) => flag_along(moved(flag.frame())?, flag.line().dir())?,
        PoseValue::Frame(f) => PoseValue::Frame(moved(f)?),
        PoseValue::Direction { .. } => {
            unreachable!("the door admits no direction at a slide: it has no position")
        }
    })
}

/// **A pose turned by `angle` about the line `(at, dir)`**, by the
/// right-hand rule: a rigid motion, so each direction is the motion's
/// turn of a unit one.
///
/// # Errors
///
/// [`NodeErrorKind::Motion`] where the turn is no motion.
pub(crate) fn spin<T: Decide>(
    value: PoseValue<T>,
    at: Point3<T>,
    dir: UnitVec3<T>,
    angle: geom_core::Angle<T>,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let turn =
        RigidMotion::rotation_about_axis_by(at, dir, angle).map_err(NodeErrorKind::Motion)?;
    // A turned point takes `q + R·(p − q)`, which widens by its offset
    // from the axis, not by the composite map's anchor.
    let point = |p| geom_core::Affine3::rotate_point_about_unit_axis_by(at, dir, angle, p);
    Ok(match value {
        PoseValue::Point { position } => PoseValue::Point {
            position: point(position),
        },
        PoseValue::Direction { dir } => PoseValue::Direction {
            dir: turn.turn(dir),
        },
        PoseValue::Axis(line) => PoseValue::axis_through(point(line.foot()), turn.turn(line.dir())),
        // `p · n = c` turned to `q + R (p − q)`: its offset along `R n`
        // is `c + q · (R n − n)`.
        PoseValue::Plane { normal, offset } => {
            let turned = turn.turn(normal);
            let q = at - Point3::origin();
            PoseValue::Plane {
                normal: turned,
                offset: offset + q.dot(turned.get()) - q.dot(normal.get()),
            }
        }
        PoseValue::Pivot { point: p, dir } => PoseValue::Pivot {
            point: point(p),
            dir: turn.turn(dir),
        },
        PoseValue::Flag(flag) => flag_along(
            turn.compose(flag.frame()).map_err(NodeErrorKind::Motion)?,
            turn.turn(flag.line().dir()),
        )?,
        PoseValue::Frame(f) => PoseValue::Frame(turn.compose(f).map_err(NodeErrorKind::Motion)?),
    })
}

/// **A pose's opposite sense**: a direction, an axis, a pivot or a plane
/// reversed, a frame half-turned about its own x, a flag about the line
/// in its plane perpendicular to its own. A point has no sense.
///
/// # Errors
///
/// The direction door's refusal where a frame's reversed axes are no
/// frame at `b`.
pub(crate) fn flip<T: Decide>(
    value: PoseValue<T>,
    b: geom_core::predicate::Band,
) -> Result<PoseValue<T>, NodeErrorKind> {
    Ok(match value.sense_reversed() {
        Ok(reversed) => reversed,
        // A half-turn about the frame's own x: `u` kept, `v` and the
        // normal reversed.
        Err(PoseValue::Frame(f)) => PoseValue::Frame(
            frame_axes(f.origin(), f.linear().c0, -f.linear().c1, b)
                .map_err(DirectionRefusal::node_error)?,
        ),
        Err(PoseValue::Flag(flag)) => PoseValue::Flag(flag.flipped()),
        Err(PoseValue::Point { .. }) => {
            unreachable!("the door admits no point at a flip: a point has no sense")
        }
        Err(_) => unreachable!("a direction, an axis, a pivot or a plane reverses"),
    })
}

/// A construction's direction decision found its zero: the degenerate
/// case, refused, or an escalation as any direction's.
fn degenerate(error: UnitVec3Error, construction: PoseConstruction) -> NodeErrorKind {
    match error {
        UnitVec3Error::Degenerate | UnitVec3Error::UnderflowedLength => {
            NodeErrorKind::PoseDegenerate { construction }
        }
        other => refusal(other, POSE_DIRECTION_ROLE, pose_direction_escalated),
    }
}

/// **A pose read off the geometry a selection names**: a face's plane
/// (its outward normal, DM1a), a carrier's axis or an edge's line, a
/// carrier's centre or a vertex's point, a pivot's axis and point.
/// Stored facts copied out; a carrier without the pose refuses typed.
fn read_off<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    (results, params): (&View<'_, T>, &VarEnv<T>),
    slot: OperandSlot,
    of: VarId,
    pose: VarKind,
    band: geom_core::Band,
) -> Result<Posed<T>, NodeErrorKind> {
    // The body a selection reads is projected here, for the pose's own
    // reads: `results` is its seat's view, unprojected.
    let projected = super::project_selection(doc, slot, of, results, params)?;
    let results = projected.as_ref().unwrap_or(results);
    let (at, ent) = select_one(doc, results, slot, of, params)?;
    let framed = super::read_body(results, at)?;
    // In the coordinates of the body it is read off.
    Ok(Posed {
        value: read_off_body(framed.body(), ent.key, pose, band)?,
        frame: framed.frame().clone(),
    })
}

/// **A pose of `kind` read off a face and a cell beside it**, whose read of
/// the cell is `which` ([`beside_a_face`]).
fn off_a_face<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    doc: &crate::doc::Doc<ProfileProgram>,
    (results, params): (&View<'_, T>, &VarEnv<T>),
    slot: OperandSlot,
    (face, cell): (VarId, VarId),
    kind: (VarKind, PoseRead),
    band: geom_core::Band,
) -> Result<Posed<T>, NodeErrorKind> {
    let read = |of| -> Result<_, NodeErrorKind> {
        let projected = super::project_selection(doc, slot, of, results, params)?;
        let results = projected.as_ref().unwrap_or(results);
        let (at, ent) = select_one(doc, results, slot, of, params)?;
        Ok((super::read_body(results, at)?, ent.key))
    };
    if !one_body(doc, params, slot, face, cell)? {
        return Err(not_of_the_face(kind));
    }
    let (framed, face) = read(face)?;
    let (_, cell) = read(cell)?;
    beside_a_face(&framed, (face, cell), kind, band)
}

/// The refusal of a pose of `kind` whose read `which` is no part of its
/// face ([`PoseReadFault::NotOfTheFace`]): a cell of another body bounds no
/// such face.
fn not_of_the_face((kind, which): (VarKind, PoseRead)) -> NodeErrorKind {
    NodeErrorKind::PoseRead {
        pose: kind,
        fault: PoseReadFault::NotOfTheFace { read: which },
    }
}

/// **A pose of `kind` read off the flat face `face` and the cell `cell` of
/// one body**: a flag off an edge ([`PoseDef::Flag`]), a pivot off a vertex
/// ([`PoseDef::PivotAt`]). The one read of a face and a cell beside it, a
/// definition's and [`entity_pose_beside`]'s.
fn beside_a_face<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    framed: &crate::eval::Framed<T>,
    (face, cell): (names::EntityKey, names::EntityKey),
    (kind, _): (VarKind, PoseRead),
    band: geom_core::Band,
) -> Result<Posed<T>, NodeErrorKind> {
    let body = framed.body();
    let PoseValue::Plane { normal, .. } =
        read_off_body(body, face, K::Plane, band).map_err(|e| match e {
            NodeErrorKind::PoseRead { fault, .. } => NodeErrorKind::PoseRead { pose: kind, fault },
            other => other,
        })?
    else {
        unreachable!("a face read as a plane is one")
    };
    let Some(face) = names::EntityKey::face(face) else {
        unreachable!("the door admits a face alone here")
    };
    let value = if let Some(edge) = names::EntityKey::edge(cell) {
        flag_in_body(body, (face, normal), edge, band)?
    } else if let Some(vertex) = names::EntityKey::vertex(cell) {
        pivot_in_body(body, (face, normal), vertex)?
    } else {
        unreachable!("the door admits an edge at a flag and a vertex at a pivot")
    };
    Ok(Posed {
        value,
        frame: framed.frame().clone(),
    })
}

/// **A flag read off a face and its edge** ([`PoseDef::Flag`]), in the
/// coordinates of the body both are in: the face's outward normal, the
/// edge's line, and the side the face lies on.
fn flag_in_body<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    body: &topo::Body<T>,
    (face, normal): (topo::FaceKey, UnitVec3<T>),
    edge: topo::EdgeKey,
    band: geom_core::Band,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let fault = |fault| NodeErrorKind::PoseRead {
        pose: K::Flag,
        fault,
    };
    let readback = |error| fault(PoseReadFault::Readback { error });
    let carrier = topo::readback::edge_carrier_kind(body, edge).map_err(readback)?;
    if !Carrier::Curve(carrier).has(K::Flag) {
        return Err(fault(PoseReadFault::NotStraight { carrier }));
    }
    // The edge's own direction is its `plus` half's, which walks the
    // face on that side with the face on its left; the other half walks
    // its face the other way.
    let sides = topo::readback::edge_sides(body, edge).map_err(readback)?;
    let along = match (sides.plus.face == face, sides.minus.face == face) {
        (true, true) => return Err(fault(PoseReadFault::BothSides)),
        (false, false) => {
            return Err(fault(PoseReadFault::NotOfTheFace {
                read: PoseRead::Edge,
            }));
        }
        (plus, _) => plus,
    };
    let line = topo::readback::edge_pose(body, edge).map_err(readback)?;
    let run = pose_unit(line.axis, AXIS_DIRECTION_ROLE, band)
        .map(crate::mate::solve::on_its_axis)
        .map_err(DirectionRefusal::node_error)?;
    let run = if along { run } else { -run };
    // An edge may stand off its face's plane by up to the tolerance, so
    // the flag stands on the line's foot there: its plane is the one a
    // plane pose of the same face reads.
    let on_face = topo::readback::face_pose(body, face)
        .map_err(readback)?
        .origin;
    let n = normal.get();
    let at = RigidMotion::from_aim_and_reference(
        line.origin - n * (line.origin - on_face).dot(n),
        normal,
        run.get(),
        topo::PoseQueryRead::UnitNorm,
        band,
    )
    .map_err(|e| refusal(e.error, AXIS_DIRECTION_ROLE, pose_direction_escalated))?;
    flag_at(at)
}

/// **A pivot read off a face and its vertex** ([`PoseDef::PivotAt`]), in
/// the coordinates of the body both are in: the face's outward normal
/// through the vertex.
fn pivot_in_body<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    body: &topo::Body<T>,
    (face, normal): (topo::FaceKey, UnitVec3<T>),
    vertex: topo::VertexKey,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let fault = |fault| NodeErrorKind::PoseRead {
        pose: K::Pivot,
        fault,
    };
    let point = topo::readback::vertex_point(body, vertex)
        .map_err(|error| fault(PoseReadFault::Readback { error }))?;
    let bounds = body.face(face).is_some_and(|view| {
        view.half_edges()
            .into_iter()
            .any(|he| body.get_half_edge(he).is_some_and(|h| h.start == vertex))
    });
    if !bounds {
        return Err(fault(PoseReadFault::NotOfTheFace {
            read: PoseRead::Vertex,
        }));
    }
    Ok(PoseValue::Pivot { point, dir: normal })
}

/// **Whether two selections read one body**: through any sources, one
/// variable at one member's index values.
pub(super) fn one_body<T: topo::AtRestPolicy + Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    params: &VarEnv<T>,
    slot: OperandSlot,
    a: VarId,
    b: VarId,
) -> Result<bool, NodeErrorKind> {
    let body = |of: VarId| {
        let Some(select) = doc.selection(of) else {
            return Err(NodeErrorKind::UnresolvedRead { slot, var: of });
        };
        let body = doc.selected_body(select);
        let at = body
            .at
            .iter()
            .enumerate()
            .map(|(k, &index)| {
                crate::expr::eval_var_count(index, params).map_err(|source| NodeErrorKind::Expr {
                    slot: crate::SlotId::Index { seat: slot, k },
                    source,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let read = doc
            .pick_path(body.read)
            .unwrap_or_else(|| (body.read, Vec::new()));
        Ok::<_, NodeErrorKind>((read, at))
    };
    Ok(body(a)? == body(b)?)
}

/// **The cell a pose is read directly off**: the selection a point, an
/// axis or a plane definition reads, and the pose's kind. `None` for
/// any other variable. A measure reads such a pose off its cell
/// ([`read_off_cell`]), and the quieting rule sees it as that cell.
pub(crate) fn read_directly_off<P>(
    doc: &crate::doc::Doc<P>,
    var: VarId,
) -> Option<(VarId, VarKind)> {
    let held = doc.var(var)?;
    let VarDef::Pose(PoseDef::Axis { of } | PoseDef::Point { of } | PoseDef::Plane { face: of }) =
        held.def()
    else {
        return None;
    };
    doc.selection(*of).map(|_| (*of, held.kind()))
}

/// **The pose `kind` read off the entity `ent` of the seat's body**, as
/// a measure's reference: [`read_off_body`]'s table, read in the body's
/// own coordinates and carried into its reader's frame
/// ([`crate::eval::Seat`]), with the reach of the face it is read off as
/// the lever a tilt between two axes is priced over (`None` off an edge
/// or a vertex).
///
/// # Errors
///
/// [`read_off_body`]'s, where the cell has no such pose; the direction
/// door's refusal of a carried direction.
pub(crate) fn read_off_cell<T: crate::mate::SolveScalar + geom_brep::ScalarLanes>(
    seat: crate::eval::Seat<'_, T>,
    ent: names::EntityRef,
    kind: VarKind,
    band: geom_core::Band,
) -> Result<crate::eval::measure::Carrier<'static, T>, NodeErrorKind> {
    let body = seat.body();
    let own = read_off_body(body, ent.key, kind, band)?;
    let at = |value: &PoseValue<T>| {
        crate::eval::measure::Pose::of(value)
            .unwrap_or_else(|| unreachable!("a cell reads a point, an axis or a plane off it"))
    };
    // The reach is a distance, read about the pose's own point.
    let reach = names::EntityKey::face(ent.key)
        .and_then(|face| crate::eval::measure::reach_of(body, face, at(&own).at(), band));
    let value = match seat.motion() {
        None => own,
        Some(motion) => carried(own, motion, band)?,
    };
    Ok(crate::eval::measure::Carrier::Pose {
        pose: at(&value),
        reach,
    })
}

/// **The pose `kind` the entity `key` of `framed`'s body gives**, in the
/// body's space: [`read_off_body`]'s answer, a direction being a face's
/// plane's normal where it has one and otherwise its axis's direction.
/// `None` where the entity has no such pose: no definition of `kind`
/// reads an entity of `key`'s kind, or its carrier has none.
///
/// # Errors
///
/// What the evaluator refuses a definition reading the entity with, for
/// a pose its carrier has: a read-back fault
/// ([`PoseReadFault::Readback`]), or a direction the band leaves
/// undecided.
pub(crate) fn entity_pose<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    framed: &crate::eval::Framed<T>,
    key: names::EntityKey,
    kind: VarKind,
    tol: Tol,
) -> Result<Option<PoseValue<T>>, NodeErrorKind> {
    use crate::pose::PoseRole;
    let through: &[(VarKind, Option<PoseRole>)] = match kind {
        K::Plane | K::Axis | K::Point | K::Pivot => &[(kind, None)],
        K::Direction => &[
            (K::Plane, Some(PoseRole::Normal)),
            (K::Axis, Some(PoseRole::Direction)),
        ],
        _ => return Ok(None),
    };
    let b = band(tol)?;
    for &(pose, role) in through {
        let read = match pose {
            K::Plane => PoseDef::<(), ()>::Plane { face: () },
            K::Axis => PoseDef::Axis { of: () },
            K::Pivot => PoseDef::Pivot { of: () },
            _ => PoseDef::Point { of: () },
        };
        let admitted = read
            .reads()
            .iter()
            .all(|(_, _, _, seat)| seat.selection_kind(key.kind()).is_some());
        if !admitted {
            continue;
        }
        let value = match read_off_body(framed.body(), key, pose, b) {
            Ok(value) => value,
            Err(NodeErrorKind::PoseRead {
                fault:
                    PoseReadFault::NotPlanar { .. }
                    | PoseReadFault::NoAxis { .. }
                    | PoseReadFault::NoCentre { .. }
                    | PoseReadFault::NoPivot { .. },
                ..
            }) => continue,
            Err(refusal) => return Err(refusal),
        };
        let frame = framed.frame().clone();
        return Posed { value, frame }
            .through(role)
            .in_its_space(b)
            .map(Some);
    }
    Ok(None)
}

/// **The pose `kind` a flat face gives with the entity beside it**, in
/// their bodies' space: what the definition reading the two evaluates to.
/// A flag off a face and its edge ([`PoseDef::Flag`]) or two faces read as
/// planes ([`PoseDef::Cut`]), a pivot off a face and its vertex
/// ([`PoseDef::PivotAt`]). `one_body` says whether the two are read in one
/// body, as an edge or a vertex of the face is. `None` where no definition
/// of `kind` reads two such entities.
///
/// # Errors
///
/// What the evaluator refuses that definition with.
pub(crate) fn entity_pose_beside<T: topo::AtRestPolicy + crate::mate::SolveScalar>(
    [(framed, face), (beside, cell)]: [(&crate::eval::Framed<T>, names::EntityKey); 2],
    one_body: bool,
    kind: VarKind,
    tol: Tol,
) -> Result<Option<PoseValue<T>>, NodeErrorKind> {
    let b = band(tol)?;
    if names::EntityKey::face(face).is_none() {
        return Ok(None);
    }
    let read = match (kind, cell.kind()) {
        (K::Flag, names::EntityKind::Edge) => (kind, PoseRead::Edge),
        (K::Pivot, names::EntityKind::Vertex) => (kind, PoseRead::Vertex),
        (K::Flag, names::EntityKind::Face) => {
            let plane = |framed: &crate::eval::Framed<T>, key| {
                Ok::<_, NodeErrorKind>(Posed {
                    value: read_off_body(framed.body(), key, K::Plane, b)?,
                    frame: framed.frame().clone(),
                })
            };
            let first = plane(framed, face)?;
            let second = plane(beside, cell)?.read_into(&first.frame, b)?;
            let (
                PoseValue::Plane { normal, offset },
                PoseValue::Plane {
                    normal: across,
                    offset: at,
                },
            ) = (first.value, second)
            else {
                unreachable!("a face read as a plane is one")
            };
            let cut = crate::pose::CutOf::PlaneByPlane;
            let refused = PoseConstruction::Cut { cut };
            let line = meeting_line((normal, offset), (across, at), refused, b, || Ok(None))?;
            return Posed {
                value: flag_of_a_cut(normal, line, b)?,
                frame: first.frame,
            }
            .in_its_space(b)
            .map(Some);
        }
        _ => return Ok(None),
    };
    if !one_body {
        return Err(not_of_the_face(read));
    }
    beside_a_face(framed, (face, cell), read, b)?
        .in_its_space(b)
        .map(Some)
}

/// [`read_off`]'s read of the entity `key` of `body`, in the body's
/// coordinates.
fn read_off_body<T: crate::mate::SolveScalar>(
    body: &topo::Body<T>,
    key: names::EntityKey,
    pose: VarKind,
    band: geom_core::Band,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let fault = |fault| NodeErrorKind::PoseRead { pose, fault };
    let readback = |error| fault(PoseReadFault::Readback { error });
    // A carrier's stored direction is unit up to its rounding, and is
    // decided as any pose direction is; one on an axis exactly is that
    // axis, so the offset or foot read against it is no wider than the
    // stored point.
    let unit = |v: Vec3<T>, role| {
        pose_unit(v, role, band)
            .map(crate::mate::solve::on_its_axis)
            .map_err(DirectionRefusal::node_error)
    };
    if let Some(vertex) = names::EntityKey::vertex(key) {
        return match pose {
            K::Point => Ok(PoseValue::Point {
                position: topo::readback::vertex_point(body, vertex).map_err(readback)?,
            }),
            _ => unreachable!("the door admits a vertex at a point read alone"),
        };
    }
    if let Some(edge) = names::EntityKey::edge(key) {
        let kind = topo::readback::edge_carrier_kind(body, edge).map_err(readback)?;
        let carrier = Carrier::Curve(kind);
        let pose_of = topo::readback::edge_pose(body, edge).map_err(readback)?;
        return match pose {
            K::Axis if carrier.has(pose) => Ok(PoseValue::axis_through(
                pose_of.origin,
                unit(pose_of.axis, AXIS_DIRECTION_ROLE)?,
            )),
            K::Axis => Err(fault(PoseReadFault::NoAxis { carrier })),
            K::Point if carrier.has(pose) => Ok(PoseValue::Point {
                position: pose_of.origin,
            }),
            K::Point => Err(fault(PoseReadFault::NoCentre { carrier })),
            K::Pivot if carrier.has(pose) => Ok(PoseValue::Pivot {
                point: pose_of.origin,
                dir: unit(pose_of.axis, AXIS_DIRECTION_ROLE)?,
            }),
            K::Pivot => Err(fault(PoseReadFault::NoPivot { carrier })),
            _ => unreachable!("the door admits an edge at an axis, a point or a pivot read alone"),
        };
    }
    let Some(face) = names::EntityKey::face(key) else {
        unreachable!("a selection names a face, an edge or a vertex")
    };
    let kind = topo::readback::face_carrier_kind(body, face).map_err(readback)?;
    let carrier = Carrier::Surface(kind);
    match pose {
        K::Plane if carrier.has(pose) => {
            let face_pose = topo::readback::face_pose(body, face).map_err(readback)?;
            // DM1a: the outward normal is the chart axis folded through
            // the face's sense — the bit selects, nothing is computed.
            let normal = OutwardNormal::from_chart(face_pose.axis, face_pose.sense).vec();
            Ok(PoseValue::plane_through(
                face_pose.origin,
                unit(normal, PLANE_NORMAL_ROLE)?,
            ))
        }
        K::Plane => Err(fault(PoseReadFault::NotPlanar { carrier: kind })),
        K::Axis if carrier.has(pose) => {
            let face_pose = topo::readback::face_pose(body, face).map_err(readback)?;
            Ok(PoseValue::axis_through(
                face_pose.origin,
                unit(face_pose.axis, AXIS_DIRECTION_ROLE)?,
            ))
        }
        K::Axis => Err(fault(PoseReadFault::NoAxis { carrier })),
        K::Point if carrier.has(pose) => Ok(PoseValue::Point {
            position: topo::readback::face_pose(body, face)
                .map_err(readback)?
                .origin,
        }),
        K::Point => Err(fault(PoseReadFault::NoCentre { carrier })),
        K::Pivot if carrier.has(pose) => {
            let face_pose = topo::readback::face_pose(body, face).map_err(readback)?;
            Ok(PoseValue::Pivot {
                point: face_pose.origin,
                dir: unit(face_pose.axis, AXIS_DIRECTION_ROLE)?,
            })
        }
        K::Pivot => Err(fault(PoseReadFault::NoPivot { carrier })),
        _ => unreachable!(
            "the door admits a face at a plane, an axis, a point or a pivot read alone"
        ),
    }
}

/// **One word of the stream a node's content key reads off the pose
/// definitions it reads** (`tag::pose` states the grammar).
pub(crate) enum PoseWord<T> {
    /// A structural word.
    Tag(u8),
    /// A count or an operand's place.
    Count(u64),
    /// A selection's name.
    Name(names::StableName),
    /// A scalar at the lane and at the nominal, and the fraction of a
    /// turn its definition is.
    Value(T, f64, Option<crate::expr::Ratio>),
}

/// **The words a node's content key reads off its pose definitions**,
/// `None` for a node reading none, so its key is the stream it was.
///
/// A walk of the recipe beside the node's list of reads
/// ([`super::seen_reads`]), not of the list: it keys what each read does
/// with what it sees (a definition's arms, roles and scalars, a
/// selection's names, a member read's index values), which the list,
/// one view per operation read, does not hold; and it is handed no
/// value of any operation, so it reads none.
///
/// # Errors
///
/// [`NodeErrorKind::PoseScalar`] for a scalar that does not evaluate at
/// the lane or the nominal.
pub(crate) fn key_words<T: Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    node: &Node<ProfileProgram>,
    env: &VarEnv<T>,
    nominal: &VarEnv<f64>,
) -> Result<Option<Vec<PoseWord<T>>>, NodeErrorKind> {
    use crate::eval::tag::pose as w;
    let mut out = Vec::new();
    for (place, (seat, var)) in node.operand_rows().into_iter().enumerate() {
        if seat == OperandSlot::AxisLine {
            if let Some((_, line)) = doc.axis_line(node) {
                out.push(PoseWord::Tag(w::READ));
                out.push(PoseWord::Count(place as u64));
                line_words(doc, line, &mut out);
            }
            continue;
        }
        let role = node.seat_role(seat);
        // A plain read's and a plain selection's key is upstream's and
        // the names'; a pose's reads, a role, a member read and a read
        // of a picked piece say more.
        let body = match doc.selection(var) {
            Some(select) => doc.selected_body(select),
            None => doc.through_sources(var),
        };
        let part = body.is_indexed() || doc.pick(body.read).is_some();
        if role.is_none() && !part && doc.var(var).and_then(|held| held.def().pose()).is_none() {
            continue;
        }
        // The read's ports are the node's upstream for this read, each
        // once (`Doc::read_ports`); a leaf below says which of them it
        // is, so two trees that reach the same operations in another
        // arrangement key apart.
        let ports = doc.read_ports(var);
        out.push(PoseWord::Tag(w::READ));
        out.push(PoseWord::Count(place as u64));
        out.push(PoseWord::Tag(role_word(role)));
        out.push(PoseWord::Count(ports.len() as u64));
        walk(doc, (seat, var), &ports, env, nominal, &mut out)?;
    }
    Ok((!out.is_empty()).then_some(out))
}

/// **The words of the line a revolve or a screw turns about**
/// ([`crate::eval::tag::line_arm`]). A piece is keyed by where its step is
/// written and not by the step's id: the content key of the profile that
/// draws it, among the read's upstream keys, holds the program and no id,
/// so an edit that moves the id to another step moves this key.
fn line_words<T>(
    doc: &crate::doc::Doc<ProfileProgram>,
    line: &crate::Pose2Def,
    out: &mut Vec<PoseWord<T>>,
) {
    use crate::eval::tag::{line_arm as arm, pose as w};
    use crate::names::PieceRole;
    use crate::pose2::{Pose2Def, SketchAxis};
    out.push(PoseWord::Tag(w::LINE));
    let piece = match line {
        Pose2Def::Moved { axis, .. } => {
            out.push(PoseWord::Tag(match axis {
                SketchAxis::X => arm::X,
                SketchAxis::Y => arm::Y,
            }));
            return;
        }
        Pose2Def::Along { piece } => piece,
    };
    let written = doc
        .profile_of_step(piece.step)
        .and_then(|at| match doc.node(at) {
            Some(Node::Profile(p)) => p.ids.iter().enumerate().find_map(|(loop_, steps)| {
                let step = steps.iter().position(|&held| held == piece.step)?;
                Some((loop_, step))
            }),
            _ => None,
        });
    let Some((loop_, step)) = written else {
        out.push(PoseWord::Tag(arm::GONE));
        return;
    };
    out.push(PoseWord::Tag(arm::ALONG));
    let (role, k) = match piece.role {
        PieceRole::Leg => (1, 0),
        PieceRole::RunIn => (2, 0),
        PieceRole::Arc => (3, 0),
        PieceRole::RunOut => (4, 0),
        PieceRole::Piece(k) => (5, u64::from(k)),
    };
    let head = [
        loop_ as u64,
        step as u64,
        role,
        k,
        piece.member.len() as u64,
    ];
    out.extend(head.map(PoseWord::Count));
    for &(index, k) in &piece.member {
        let words = [u64::from(index.0.ordinal()), index.0.digest(), u64::from(k)];
        out.extend(words.map(PoseWord::Count));
    }
}

fn walk<T: Decide>(
    doc: &crate::doc::Doc<ProfileProgram>,
    (seat, var): (OperandSlot, VarId),
    ports: &[(crate::RecipeNodeId, u8)],
    env: &VarEnv<T>,
    nominal: &VarEnv<f64>,
    out: &mut Vec<PoseWord<T>>,
) -> Result<(), NodeErrorKind> {
    use crate::eval::tag::{pose as w, pose_arm as arm};
    let def = doc.var(var).map(crate::Var::def);
    // Which of the read's ports `at` is: its place in the upstream list.
    let port_word = |at: Option<(crate::RecipeNodeId, u8)>| {
        PoseWord::Count(
            at.and_then(|at| ports.iter().position(|&p| p == at))
                .map_or(u64::MAX, |place| place as u64),
        )
    };
    match def {
        Some(VarDef::Select(select)) => {
            out.push(PoseWord::Tag(w::SELECTION));
            out.push(port_word(doc.read_ports(select.body.read).first().copied()));
            // A member read is that member: its index values key it, a
            // selection of a source of a member as that member's.
            let body = match select.body.is_indexed() {
                true => select.body.clone(),
                false => doc.through_sources(select.body.read),
            };
            out.push(PoseWord::Count(body.at.len() as u64));
            for (k, &index) in body.at.iter().enumerate() {
                let value = crate::expr::eval_var_count(index, env).map_err(|source| {
                    NodeErrorKind::Expr {
                        slot: crate::SlotId::Index { seat, k },
                        source,
                    }
                })?;
                out.push(PoseWord::Count(value as u64));
            }
            // A selection in a pick is in that piece: its whole path keys
            // it, an inner pick's steps among them.
            if let Some((_, path)) = doc.pick_path(body.read) {
                out.push(PoseWord::Count(path.len() as u64));
                out.extend(path.iter().map(|step| PoseWord::Count(step.0.digest())));
            }
            out.push(PoseWord::Count(select.names.len() as u64));
            out.extend(select.names.iter().cloned().map(PoseWord::Name));
        }
        Some(VarDef::Pose(def)) => {
            out.push(PoseWord::Tag(w::DEFINITION));
            out.push(PoseWord::Tag(match def {
                PoseDef::Plane { .. } => arm::PLANE,
                PoseDef::Axis { .. } => arm::AXIS,
                PoseDef::Point { .. } => arm::POINT,
                PoseDef::Flag { .. } => arm::FLAG,
                PoseDef::Cut { .. } => arm::CUT,
                PoseDef::Pivot { .. } => arm::PIVOT,
                PoseDef::PivotAt { .. } => arm::PIVOT_AT,
                PoseDef::Slide { .. } => arm::SLIDE,
                PoseDef::Spin { .. } => arm::SPIN,
                PoseDef::Through { .. } => arm::THROUGH,
                PoseDef::Flip { .. } => arm::FLIP,
                PoseDef::Carried { .. } => arm::CARRIED,
                PoseDef::FaceChart { .. } => arm::FACE_CHART,
            }));
            if let PoseDef::FaceChart { orient, .. } = def {
                out.extend(crate::eval::orientation_words(*orient).map(PoseWord::Tag));
            }
            for (_, &read, role, _) in def.reads() {
                out.push(PoseWord::Tag(role_word(role)));
                walk(doc, (seat, read), ports, env, nominal, out)?;
            }
            for (slot, &scalar) in def.scalars() {
                let dim = slot.dimension();
                let at = |source| NodeErrorKind::PoseScalar {
                    var: scalar,
                    source,
                };
                out.push(PoseWord::Value(
                    eval_var(scalar, dim, env).map_err(at)?,
                    eval_var(scalar, dim, nominal).map_err(at)?,
                    env.turns.get(&scalar).copied(),
                ));
            }
        }
        // A picked piece is that piece: its whole path keys it, after a
        // count of no index values, which a member read never has.
        Some(VarDef::Source(_) | VarDef::Pick(_))
            if doc.pick(doc.through_sources(var).read).is_some() =>
        {
            let path = doc
                .pick_path(doc.through_sources(var).read)
                .map_or_else(Vec::new, |(_, path)| path);
            out.push(PoseWord::Tag(w::SOURCE));
            out.push(PoseWord::Count(0));
            out.push(PoseWord::Count(path.len() as u64));
            out.extend(path.iter().map(|step| PoseWord::Count(step.0.digest())));
        }
        // A source of a member is that member: its index values key it.
        Some(VarDef::Source(_)) if doc.through_sources(var).is_indexed() => {
            let body = doc.through_sources(var);
            out.push(PoseWord::Tag(w::SOURCE));
            out.push(PoseWord::Count(body.at.len() as u64));
            for (k, &index) in body.at.iter().enumerate() {
                let value = crate::expr::eval_var_count(index, env).map_err(|source| {
                    NodeErrorKind::Expr {
                        slot: crate::SlotId::Index { seat, k },
                        source,
                    }
                })?;
                out.push(PoseWord::Count(value as u64));
            }
        }
        // An output, whose key the upstream list carries at the place
        // this word names, or a read the door admits at no pose seat.
        Some(VarDef::Output { node, port }) => {
            out.push(PoseWord::Tag(w::OUTPUT));
            out.push(port_word(Some((*node, *port))));
        }
        Some(
            VarDef::Free(_)
            | VarDef::Defined(_)
            | VarDef::Pose2(_)
            | VarDef::Pick(_)
            | VarDef::Source(_)
            | VarDef::Threads(_)
            | VarDef::Size(_)
            | VarDef::Index(_)
            | VarDef::Text(_)
            | VarDef::Font(_),
        )
        | None => {
            out.push(PoseWord::Tag(w::OUTPUT));
            out.push(port_word(None));
        }
    }
    Ok(())
}

/// A read's role word ([`crate::eval::tag::pose_role`]), a plain
/// read's included.
pub(crate) fn role_word(role: Option<crate::pose::PoseRole>) -> u8 {
    use crate::eval::tag::pose_role as w;
    use crate::pose::PoseRole as R;
    match role {
        None => w::PLAIN,
        Some(R::X) => w::X,
        Some(R::Y) => w::Y,
        Some(R::Z) => w::Z,
        Some(R::Origin) => w::ORIGIN,
        Some(R::Xy) => w::XY,
        Some(R::Yz) => w::YZ,
        Some(R::Zx) => w::ZX,
        Some(R::Normal) => w::NORMAL,
        Some(R::Direction) => w::DIRECTION,
        Some(R::Axis) => w::PIVOT_AXIS,
        Some(R::Point) => w::PIVOT_POINT,
        Some(R::Plane) => w::FLAG_PLANE,
        Some(R::Line) => w::FLAG_LINE,
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod held_text {
    use geom_core::{Band, Indeterminate, MarginDiag, UnitVec3Error};

    use crate::eval::NodeErrorKind;
    use crate::pose::PoseConstruction;

    /// **A pose construction's undecided direction keeps its sentence**
    /// (D10's pose ground is held): through this door it is a
    /// [`NodeErrorKind::PoseDirectionEscalated`], said "too close to
    /// call" with the bare escalation's tail.
    #[test]
    fn a_pose_constructions_undecided_direction_keeps_its_sentence() {
        let source = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).expect("zero < escalate"),
            predicate: topo::PoseQueryRead::UnitNorm.erased(),
            terminal_sliver: false,
        };
        let got = super::degenerate(UnitVec3Error::Escalated(source), PoseConstruction::Through);
        assert!(
            matches!(got, NodeErrorKind::PoseDirectionEscalated { .. }),
            "{got:?}"
        );
        assert_eq!(
            got.to_string(),
            "whether a direction has any length is too close to call: margin 5e-9 lies inside \
             the ambiguity band (1e-9, 1e-8) — a near-coincidence; Recourse: move the geometry, \
             or, if this size is intended, tighten the tolerance below 5e-10 m"
        );
    }
}
