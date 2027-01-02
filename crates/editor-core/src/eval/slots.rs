//! Slot evaluation: every variable a node's slots read, looked up in the
//! node's deterministic slot order through ONE door — the single place
//! expression failures acquire their (node, slot) context (spec D2)
//! and the single source of values for BOTH the content key and the op
//! wiring (they must never disagree).
//!
//! The door is the one SPELLING of the read, not a count of reads.
//! Its askers:
//! - `eval_node`, twice per node: once at the evaluation scalar, whose
//!   values the op runs on and the key's lane half holds, and once at
//!   the document's nominal, whose values the key's other half holds
//!   (`super::tag::slot`);
//! - a pose read of the axis a revolve or a screw turns about
//!   (`super::wire::pose`), which reads that node's slots at the lane.
//!
//! A slot's variable is read in exactly one loop
//! ([`eval_rows`]), and a refusal at any of them arrives in one shape.

use geom_core::{Decide, Vec3};

use crate::expr::{EvalError, VarEnv, eval_var, eval_var_count};
use crate::node::{Node, SlotId};
use crate::pose2::SketchAxis;
use crate::var::VarId;

/// An evaluated slot: continuous scalar or exact count.
#[derive(Debug, Clone, Copy)]
pub(crate) enum SlotVal<T> {
    /// A continuous value in kernel units, and the fraction of a turn
    /// an angle's definition is, where it is one ([`VarEnv::turns`]).
    Scalar(T, Option<crate::expr::Ratio>),
    /// An exact structural count.
    Count(i64),
}

/// All of a node's evaluated slots, in `Doc::slots` order: the numbers
/// of the line a revolve turns about among them.
pub(crate) type SlotValues<T> = Vec<(SlotId, SlotVal<T>)>;

/// Evaluates every slot; the first failure returns with its slot.
///
/// Profile and path nodes are EXEMPT (empty result): their program slots
/// resolve at f64 in `eval_node`'s dedicated stage (LIB-SWITCH §4b —
/// the C6 f64 pin), never at the lane scalar, and their key
/// contribution is the resolved program stream, not slot values
/// (`super::tag::slot` carries what that means for the nominal half).
///
/// Assertion nodes are exempt too: a claim's bound slots may read a
/// measured value, which no construction's environment holds, so
/// `eval_node` reads them with the measured values bound
/// (`super::measure::observe`), beside a value claim's payload.
pub(crate) fn eval_slots<T: Decide, P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    node: &Node<P>,
    env: &VarEnv<T>,
) -> Result<SlotValues<T>, (SlotId, EvalError)> {
    if matches!(node, Node::Profile(_) | Node::Path(_) | Node::Assertion(_)) {
        return Ok(Vec::new());
    }
    eval_rows(doc.slot_rows(node), env)
}

/// **The one loop that evaluates slot rows**, in the order given: a
/// structural slot as an exact count, every other as a scalar. The
/// first failure returns with its slot.
pub(crate) fn eval_rows<'e, T: Decide>(
    rows: impl IntoIterator<Item = (SlotId, &'e VarId)>,
    env: &VarEnv<T>,
) -> Result<SlotValues<T>, (SlotId, EvalError)> {
    rows.into_iter()
        .map(|(slot, &var)| {
            let val = if slot.is_structural() {
                SlotVal::Count(eval_var_count(var, env).map_err(|e| (slot, e))?)
            } else {
                let dim = slot.expr_dimension();
                let value = eval_var(var, dim, env).map_err(|e| (slot, e))?;
                SlotVal::Scalar(value, env.turns.get(&var).copied())
            };
            Ok((slot, val))
        })
        .collect()
}

/// The scalar in a named slot (wiring helper; `None` if absent or a
/// count). Callers state the slot they mean, so a miss is a wiring bug:
/// `wire`'s `declared` panics on it, and the D10-held readers still
/// refuse it as `NodeErrorKind::MissingSlot`.
pub(crate) fn scalar<T: Copy>(values: &SlotValues<T>, slot: SlotId) -> Option<T> {
    values.iter().find_map(|(s, v)| match v {
        SlotVal::Scalar(x, _) if *s == slot => Some(*x),
        _ => None,
    })
}

/// **The translation an extrude's slots come to** ([`Node::Extrude`]):
/// where its far end stands from its profile, in the profile's own
/// coordinates, `z` the signed depth and `x` and `y` the slides. **The
/// one reading of how a depth and a slant are written**: every reader of
/// an extrude's course takes this, and none the slots, so another form
/// of either is read here alone. `None` where the slots are no
/// extrude's.
pub(crate) fn translation<T: geom_core::Real>(values: &SlotValues<T>) -> Option<Vec3<T>> {
    Some(Vec3 {
        x: scalar(values, SlotId::Slide(SketchAxis::X))?,
        y: scalar(values, SlotId::Slide(SketchAxis::Y))?,
        z: scalar(values, SlotId::Distance)?,
    })
}

/// **Where an extrude's far end stands from its profile**, in the
/// profile's own coordinates, under `env`: `z` the signed distance
/// between the end planes, `x` and `y` how far it leans. `None` for any
/// other node, and where a slot does not evaluate.
#[must_use]
pub fn extrude_translation<T: Decide, P: crate::program::ProfilePayload>(
    node: &Node<P>,
    env: &VarEnv<T>,
) -> Option<Vec3<T>> {
    if !matches!(node, Node::Extrude { .. }) {
        return None;
    }
    translation(&eval_rows(node.own_rows(), env).ok()?)
}

/// **Whether an extrude runs along its profile's normal by
/// construction**: its slides are the constant zero, whatever its
/// variables hold and however its depth is written, which is not read.
/// `false` for a slide that only happens to be zero, and for any other
/// node.
pub(crate) fn runs_along_its_normal<P: crate::program::ProfilePayload>(
    doc: &crate::doc::Doc<P>,
    node: &Node<P>,
) -> bool {
    let Node::Extrude { slide, .. } = node else {
        return false;
    };
    let defs = crate::param_source::definitions_of(doc);
    let env = doc.nominal_env();
    let at = slide.map(|var| eval_var(var, crate::Dimension::Length, env).ok());
    states_no_slide(slide, &defs, at)
}

/// Whether an extrude's `slide` is the constant zero along both axes
/// ([`runs_along_its_normal`]), off the document's definitions and the
/// slide's values at its nominal.
pub(crate) fn states_no_slide(
    slide: &[crate::VarId; 2],
    defs: crate::param_source::Definitions<'_, '_>,
    nominal: [Option<f64>; 2],
) -> bool {
    let constant = |&var: &crate::VarId| crate::param_source::lowers_to_constant(defs, var);
    slide.iter().all(constant) && nominal == [Some(0.0); 2]
}

/// The angle in a named slot, with the form it was written in
/// ([`crate::expr::eval_angle`]'s, for a slot).
pub(crate) fn angle<T: geom_core::Real>(
    values: &SlotValues<T>,
    slot: SlotId,
) -> Option<geom_core::Angle<T>> {
    values.iter().find_map(|(s, v)| match v {
        SlotVal::Scalar(x, turns) if *s == slot => Some(crate::expr::angle_of(*x, *turns)),
        _ => None,
    })
}

/// The count in a named slot.
pub(crate) fn count<T>(values: &SlotValues<T>, slot: SlotId) -> Option<i64> {
    values.iter().find_map(|(s, v)| match v {
        SlotVal::Count(n) if *s == slot => Some(*n),
        _ => None,
    })
}
