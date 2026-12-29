//! **The blend pair's correspondence** — one module for two verbs.
//!
//! Their sharing is total. `Node::Fillet` and `Node::Chamfer` have the
//! same shape (a target input, a frozen selection, one size slot), they
//! resolve their selections through the same ladder, they run through
//! the same battery and the same surgery, they come back carrying the
//! same birth record, and one emitter names it (`names::name_blend`),
//! the minting node id telling a chamfer's names from a fillet's
//! (RECIPE-DOORS D3). Everything that distinguishes them is which slot
//! holds the size and which verb the kernel is asked for — the two
//! fields of [`BlendVerb`], the near-parallel twin the blend doors
//! themselves already refused to be (`sweep::blend::BlendRefusal`'s
//! type docs).

use topo::EdgeKey;
#[cfg(test)]
use verbs::VerbKind;
use verbs::{Blend, ScalarParam};

use super::SlotJoin;
use crate::node::SlotId;

/// **One blend verb's correspondence**, as data: what the blend
/// lowering needs to turn a `Node` into a [`verbs::Blend`].
///
/// Both fields are direct per-instance data — a function pointer and a
/// literal, no match over the kernel's verb vocabulary — so a verb the
/// vocabulary gains never opens this file.
pub(crate) struct BlendVerb<T: geom_core::Real> {
    /// **Slot value + resolved selection → the kernel verb.** The one
    /// place a document's evaluated size and canonical edge keys become
    /// a [`verbs::Blend`] payload, per instance.
    pub(crate) build: fn(Vec<EdgeKey>, T) -> Blend<T>,
    /// The size slot and the kernel parameter it is — the scalar-free
    /// half of the correspondence ([`SlotJoin`]), so the content key
    /// can read it without a lane scalar in hand.
    pub(crate) slots: SlotJoin,
}

/// The fillet's join.
pub(crate) const FILLET_SLOTS: SlotJoin = SlotJoin {
    size_slot: SlotId::Radius,
    size_param: ScalarParam::FilletRadius,
};

/// The chamfer's join.
pub(crate) const CHAMFER_SLOTS: SlotJoin = SlotJoin {
    size_slot: SlotId::ChamferDistance,
    size_param: ScalarParam::ChamferDistance,
};

/// The fillet's kernel payload. A named function rather than a closure
/// so it can be a plain `fn` pointer in the struct above.
fn build_fillet<T: geom_core::Real>(edges: Vec<EdgeKey>, radius: T) -> Blend<T> {
    Blend::Fillet { edges, radius }
}

/// The chamfer's kernel payload.
fn build_chamfer<T: geom_core::Real>(edges: Vec<EdgeKey>, distance: T) -> Blend<T> {
    Blend::Chamfer { edges, distance }
}

/// The fillet's correspondence.
///
/// A function rather than a `const` because the struct is generic in
/// the lane scalar and a module-level const cannot be: the call is
/// monomorphized and inlined, so this costs nothing at run time.
pub(crate) fn fillet<T: geom_core::Real>() -> BlendVerb<T> {
    BlendVerb {
        build: build_fillet,
        slots: FILLET_SLOTS,
    }
}

/// The chamfer's correspondence.
pub(crate) fn chamfer<T: geom_core::Real>() -> BlendVerb<T> {
    BlendVerb {
        build: build_chamfer,
        slots: CHAMFER_SLOTS,
    }
}

/// **The canonical verb name of each blend node**, which is NOT a field
/// above.
///
/// The vocabulary entry a blend node lowers to is read by exactly one
/// consumer — the content tag beside the memo machinery
/// (`verb_content_tag` in [`mod@crate::eval`]) — and it is read there
/// from the `Node` variant directly. Carrying a copy here would be a
/// second spelling of the same correspondence with nothing forcing the
/// two to agree, so this module deliberately does not hold one; the
/// tests below pin that the pair this module builds is the pair those
/// tags name.
#[cfg(test)]
pub(crate) const BLEND_VERB_KINDS: [VerbKind; 2] = [VerbKind::Fillet, VerbKind::Chamfer];

#[cfg(test)]
mod tests {
    use super::*;

    /// The two correspondences build the two verbs their names claim.
    #[test]
    fn each_correspondence_builds_its_own_verb() {
        let f: Blend<f64> = (fillet::<f64>().build)(Vec::new(), 1.0);
        let c: Blend<f64> = (chamfer::<f64>().build)(Vec::new(), 1.0);
        assert_eq!(f.kind(), VerbKind::Fillet, "the fillet built a {f:?}");
        assert_eq!(c.kind(), VerbKind::Chamfer, "the chamfer built a {c:?}");
        assert_eq!(
            [f.kind(), c.kind()],
            BLEND_VERB_KINDS,
            "the blend pair is no longer the pair this module claims"
        );
        // The slot-to-parameter join each correspondence declares must
        // name ITS OWN verb's parameter: a copy-paste that left the
        // fillet's parameter on the chamfer would otherwise attach a
        // token through the wrong flow and silently mis-source a field.
        for (verb, corr) in [
            (VerbKind::Fillet, fillet::<f64>()),
            (VerbKind::Chamfer, chamfer::<f64>()),
        ] {
            assert_eq!(
                corr.slots.size_param.verb(),
                verb,
                "{verb:?}'s correspondence names another verb's scalar parameter"
            );
        }
    }

    /// The two read different slots as different parameters, so a
    /// copy-paste that left one behind fails here.
    #[test]
    fn the_two_correspondences_share_no_literal() {
        let f = fillet::<f64>();
        let c = chamfer::<f64>();
        assert_ne!(
            f.slots.size_slot, c.slots.size_slot,
            "both verbs read one slot"
        );
        assert_ne!(
            f.slots.size_param, c.slots.size_param,
            "both verbs name one kernel scalar parameter"
        );
    }
}
