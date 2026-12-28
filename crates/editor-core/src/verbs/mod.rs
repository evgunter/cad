//! **The per-verb correspondence**: what connects a document node to
//! the kernel verb it invokes.
//!
//! The recipe layer keeps the authoring vocabulary — an [`Expr`] per
//! slot, a frozen canonical selection of [`StableName`]s, node ids for
//! inputs — because that IS the document's semantics: what an
//! expression is, what a frozen reference is, how resolution refuses.
//! None of that is a restatement of the kernel.
//!
//! What this module holds is the CORRESPONDENCE between the two
//! vocabularies where a lowering serves more than one verb: the blend
//! pair's ([`blend::BlendVerb`]), which [`SlotId`] feeds the verb's
//! scalar and how the payload is built, and the sweep pair's
//! ([`sweep::ProfileVerb`]), how the resolved arguments become a typed
//! door and how its bundle is named. A verb with one lowering of its
//! own — the boolean, the split, the shell, the draft — calls its kernel door and
//! its emitter directly from `crate::eval`'s lowering, and keeps here
//! only what another reader needs: its slot join ([`SlotJoin`]), the
//! split's tool reading, the shell's and the draft's refusal folds.
//!
//! Each kernel door hands back its own family's record, typed, so no
//! correspondence projects a record or refuses another family's.
//!
//! [`Expr`]: crate::expr::Expr
//! [`StableName`]: crate::names::StableName
//! [`SlotId`]: crate::node::SlotId

pub(crate) mod blend;
pub(crate) mod draft;
pub(crate) mod shell;
pub(crate) mod split;
pub(crate) mod sweep;

use verbs::ScalarParam;

use crate::node::SlotId;

/// **The slot ↔ parameter join of a verb with one scalar**, free of
/// the lane scalar. The document side names a slot, the kernel side
/// names a parameter, and the parameter → field flow
/// (`verbs::VerbKind::param_flow`) is keyed on the latter — so a
/// correspondence has to say which is which, or the flow cannot be
/// looked up for the value the slot produced. This is the join that
/// lets a lowering attach a slot's lowered expression identity to
/// exactly the fields the verb declares its parameter reaches, and the
/// content key feed the same slot's spelling, without either knowing
/// which verb it is holding.
///
/// It is a join, not a restatement: `ScalarParam::verb` already says
/// which verb a parameter belongs to (and each correspondence's census
/// checks it names its own verb's), but no function of the verb alone
/// can say which of the NODE's slots that parameter is — a slot is
/// document vocabulary, and a verb that one day carries two scalars
/// will need two of these. One type for every one-scalar verb (the two
/// blends, the shell, the draft), so the content key and the attach doors read
/// one shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SlotJoin {
    /// The slot whose evaluated scalar is the verb's parameter: the
    /// fillet's radius, the chamfer's setback, the shell's wall, the
    /// draft's angle.
    pub(crate) size_slot: SlotId,
    /// Which kernel scalar parameter that slot IS.
    pub(crate) size_param: ScalarParam,
}
