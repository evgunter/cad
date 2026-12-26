//! **The GUI's variables** (D10, VARIABLES-DESIGN VR2/VR6): a value
//! typed at a slot mints an anonymous variable and is offered the
//! existing variables of equal value and kind; accepting makes the slot
//! read one, declining keeps the typed one distinct; a name is proposed
//! and stored only when committed; and the value doors read a defined
//! variable as held.
// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used, clippy::panic)]

use crate::common;
use pncad::document::{
    Dimension, Doc, DocEdit, EditError, FreeVar, Node, ProfileProgram, RecipeNodeId, SlotId, VarId,
    VarName,
};
use pncad::geom_core::Tol;
use viewer::props::{self, SlotValue};
use viewer::session::{DocSession, RangeTarget, Refusal, SessionOp};

/// Two extrudes of one square, depths 8 mm and 10 mm, and two declared
/// variables holding the same number at different kinds: `w`, a
/// 12 mm length, and `k`, the scalar 0.012.
fn two_extrudes() -> (DocSession, RecipeNodeId, RecipeNodeId, VarId, VarId) {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui-variables", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let extrude = |distance: f64| Node::Extrude {
        profile: profile.into(),
        distance: common::len(distance),
        slide: pncad::document::straight(),
    };
    let (doc, a) = common::inserted(&doc, extrude(0.008), tol);
    let (doc, b) = common::inserted(&doc, extrude(0.010), tol);
    let mut session = DocSession::inline(doc, tol);
    for (name, dimension) in [("w", Dimension::Length), ("k", Dimension::Scalar)] {
        let declared = session.perform(SessionOp::DeclareVar {
            name: VarName::new(name).expect("a name"),
            value: FreeVar::continuous(dimension, 0.012),
        });
        assert!(declared.refusal.is_none(), "{name}: {:?}", declared.refusal);
    }
    let w = common::var_of(session.committed_doc(), "w");
    let k = common::var_of(session.committed_doc(), "k");
    (session, a, b, w, k)
}

fn typed(session: &mut DocSession, node: RecipeNodeId, value: f64) {
    let outcome = session.perform(SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(value),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(outcome.committed.len(), 1, "typing {value} is one edit");
}

fn offered(session: &DocSession, node: RecipeNodeId) -> Vec<VarId> {
    session
        .offered(node, SlotId::Distance)
        .into_iter()
        .map(|offer| offer.var)
        .collect()
}

fn reads(session: &DocSession, node: RecipeNodeId) -> VarId {
    session
        .committed_doc()
        .slot(node, SlotId::Distance)
        .expect("the extrude reads its distance")
}

/// **A typed value is offered every variable of equal value and of the
/// slot's kind, and no other.** `k` holds the same number as a scalar;
/// `b`'s depth is a length of another value until a value equal to it
/// is typed, when the offer names it by the slot that reads it.
#[test]
fn a_typed_value_is_offered_the_variables_of_equal_value_and_kind() {
    let (mut session, a, b, w, _k) = two_extrudes();
    assert!(
        offered(&session, a).is_empty(),
        "nothing typed, nothing offered"
    );

    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w], "w alone: k is a scalar");
    assert!(
        offered(&session, b).is_empty(),
        "the offer is the typed slot's"
    );
    let labels: Vec<String> = session
        .offered(a, SlotId::Distance)
        .into_iter()
        .map(|offer| offer.label)
        .collect();
    assert_eq!(labels, vec!["w".to_owned()], "a named variable by its name");

    typed(&mut session, a, 0.010);
    let b_reads = reads(&session, b);
    assert_eq!(offered(&session, a), vec![b_reads], "b's anonymous depth");
    let said = &session.offered(a, SlotId::Distance)[0].label;
    assert_eq!(
        said,
        &format!(
            "the distance of {}",
            viewer::nodes::spelled(&session.committed_doc().spoken(b))
        ),
        "an anonymous variable is said by the slot that reads it (VR2)"
    );
    let doc = session.committed_doc();
    let mention = pncad::document::Speaker::of(doc).var(&doc.spoken_var(b_reads));
    assert_eq!(
        &viewer::nodes::said_in(doc, &pncad::document::sentence!(mention)),
        said,
        "a sentence over the document says it as the offer's button does"
    );
}

/// **Accepting is the slot-write gesture**: one `SetParam` whose
/// formula is the variable, one undo step, the slot reading `w`, and
/// the offer closed.
#[test]
fn accepting_an_offer_makes_the_slot_read_the_variable() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    let minted = reads(&session, a);
    let before = session.history().len();

    let accepted = session.perform(SessionOp::SetSlotVariable {
        node: a,
        slot: SlotId::Distance,
        var: w,
        name: None,
    });
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    assert!(
        matches!(accepted.committed.as_slice(), [DocEdit::SetParam { .. }]),
        "{:?}",
        accepted.committed
    );
    assert_eq!(session.history().len(), before + 1, "one undo step");
    assert_eq!(reads(&session, a), w, "the slot reads w");
    assert!(
        session.committed_doc().var(minted).is_none(),
        "the typed variable, read by nothing now, is gone (VR7)"
    );
    assert!(offered(&session, a).is_empty(), "an accepted offer closes");
}

/// **Declining keeps the typed variable distinct and moves no
/// document**: no history step, the slot still reads what typing
/// minted, and nothing is offered after.
#[test]
fn declining_keeps_the_typed_variable_and_moves_no_document() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    let minted = reads(&session, a);
    let before = session.history().len();

    let declined = session.perform(SessionOp::DeclineOffer {
        node: a,
        slot: SlotId::Distance,
    });
    assert!(declined.refusal.is_none(), "{:?}", declined.refusal);
    assert!(declined.committed.is_empty(), "declining edits nothing");
    assert_eq!(session.history().len(), before, "no undo step");
    assert_eq!(reads(&session, a), minted, "the typed variable stands");
    assert_ne!(minted, w, "distinct from the one offered");
    assert!(offered(&session, a).is_empty(), "a declined offer closes");
}

/// **An offer is about the value typed, and stands only while the slot
/// reads it**: an undo puts back what the slot read before, and the
/// offer goes with it.
#[test]
fn an_offer_stands_only_while_the_slot_reads_what_was_typed() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w]);
    let undone = session.perform(SessionOp::Undo);
    assert!(undone.refusal.is_none(), "{:?}", undone.refusal);
    assert!(offered(&session, a).is_empty(), "the typed value is undone");
    // `w` moved to the depth the slot reads again: equal now, and still
    // offered nothing, since nobody typed that depth.
    let moved = session.perform(SessionOp::SetVariable {
        var: w,
        value: SlotValue::Continuous(0.008),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    assert!(
        offered(&session, a).is_empty(),
        "no offer for an untyped value"
    );
}

/// **A drag of the typed slot closes its offer**: the drag moves the
/// variable typing minted in place (Q6), and an offer is about the
/// value as typed — never about a dragged one, here equal to `b`'s.
#[test]
fn a_drag_of_the_typed_slot_closes_its_offer() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w]);
    for op in [
        SessionOp::BeginGesture {
            node: a,
            slot: SlotId::Distance,
        },
        SessionOp::PreviewGesture {
            node: a,
            slot: SlotId::Distance,
            value: 0.010,
        },
        SessionOp::CommitGesture {
            node: a,
            slot: SlotId::Distance,
        },
    ] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    }
    assert!(
        offered(&session, a).is_empty(),
        "a dragged value is offered nothing"
    );
}

/// **A move of the typed variable by its own value door closes the
/// offer** — the same rule as a drag, by the other route there is.
#[test]
fn moving_the_typed_variable_closes_its_offer() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w]);
    let minted = reads(&session, a);
    let moved = session.perform(SessionOp::SetVariable {
        var: minted,
        value: SlotValue::Continuous(0.010),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    assert_eq!(reads(&session, a), minted, "moved in place");
    assert!(offered(&session, a).is_empty());
}

/// **An edit elsewhere leaves the offer standing** (choice 2 rejects
/// closing it on any later edit): moving `k` touches neither the slot
/// nor the value typed there.
#[test]
fn an_edit_elsewhere_leaves_the_offer_standing() {
    let (mut session, a, _b, w, k) = two_extrudes();
    typed(&mut session, a, 0.012);
    let moved = session.perform(SessionOp::SetVariable {
        var: k,
        value: SlotValue::Continuous(0.5),
    });
    assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    assert_eq!(moved.committed.len(), 1, "a document edit");
    assert_eq!(offered(&session, a), vec![w]);
}

/// **A value moved away and back is not offered again**: the drag
/// closed the offer for good, and the move back is no typing.
#[test]
fn a_value_moved_back_is_not_offered_again() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w]);
    let minted = reads(&session, a);
    for value in [0.010, 0.012] {
        let moved = session.perform(SessionOp::SetVariable {
            var: minted,
            value: SlotValue::Continuous(value),
        });
        assert!(moved.refusal.is_none(), "{:?}", moved.refusal);
    }
    assert!(offered(&session, a).is_empty());
}

/// **An offer is made straight after a typing op, and neither an undo
/// nor a redo makes one**: the redo puts the typed value back, and the
/// offer the undo closed stays closed.
#[test]
fn a_redo_does_not_revive_an_offer() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w]);
    for op in [SessionOp::Undo, SessionOp::Redo] {
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        assert!(offered(&session, a).is_empty());
    }
}

/// **A typed zero is a value like any other** (G4): a typed `0 m` is
/// offered a declared free length of `+0`, at the bits, and not one of
/// `-0`.
#[test]
fn a_typed_zero_is_offered_an_equal_free_zero() {
    let (mut session, a, _b, _w, _k) = two_extrudes();
    for (name, value) in [("z", -0.0), ("o", 0.0)] {
        let declared = session.perform(SessionOp::DeclareVar {
            name: VarName::new(name).expect("a name"),
            value: FreeVar::continuous(Dimension::Length, value),
        });
        assert!(declared.refusal.is_none(), "{name}: {:?}", declared.refusal);
    }
    let (o, z) = (
        common::var_of(session.committed_doc(), "o"),
        common::var_of(session.committed_doc(), "z"),
    );
    typed(&mut session, a, 0.0);
    // The fixture's square writes its centre as typed `0 m` values, which
    // are offered too: only a default `0` is the constant.
    let offers = offered(&session, a);
    assert!(offers.contains(&o), "{o:?} is offered: {offers:?}");
    assert!(!offers.contains(&z), "-0 is not +0 at the bits: {offers:?}");
}

/// **Only a variable on offer is accepted**: once a retype moved the
/// offer off `w`, accepting `w` is refused, so a stale button cannot
/// join the slot to it.
#[test]
fn accepting_what_is_not_offered_is_refused() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    assert_eq!(offered(&session, a), vec![w]);
    typed(&mut session, a, 0.010);
    let minted = reads(&session, a);
    let accepted = session.perform(SessionOp::SetSlotVariable {
        node: a,
        slot: SlotId::Distance,
        var: w,
        name: None,
    });
    assert!(
        matches!(&accepted.refusal, Some(Refusal::NotOffered(var)) if var.id() == w),
        "{:?}",
        accepted.refusal
    );
    assert!(accepted.committed.is_empty());
    assert_eq!(reads(&session, a), minted, "the slot is untouched");
}

/// **Typed text is a typed value too, and a formula is not**: `12 mm`
/// at the slot mints and is offered `w`; `w` at the slot reads `w`
/// itself, and nothing is offered for it — not even `b`'s typed 12 mm,
/// which equals it.
#[test]
fn typed_text_is_offered_and_a_formula_is_not() {
    let (mut session, a, b, w, _k) = two_extrudes();
    let text = |session: &mut DocSession, text: &str| {
        let outcome = session.perform(SessionOp::SetSlotExpression {
            node: a,
            slot: SlotId::Distance,
            text: text.to_owned(),
        });
        assert!(outcome.refusal.is_none(), "{text}: {:?}", outcome.refusal);
    };
    text(&mut session, "12 mm");
    assert_eq!(offered(&session, a), vec![w], "a written quantity mints");
    // `b` holds a typed 12 mm too, so a read of `w` at `a` has an equal
    // variable an offer could name: only the formula keeps it unoffered.
    typed(&mut session, b, 0.012);
    text(&mut session, "w");
    assert_eq!(reads(&session, a), w);
    assert!(
        offered(&session, a).is_empty(),
        "a read of w offers nothing"
    );
}

/// **Accepting an unnamed offer names it, in the same step** (VR2: a
/// variable two slots share has a name): accepted with no name the door
/// refuses `SharedVarNeedsName` and nothing moves; accepted with one, the
/// name and the share land as one history step.
#[test]
fn an_unnamed_offer_is_accepted_under_a_name_in_one_step() {
    let (mut session, a, b, _w, _k) = two_extrudes();
    typed(&mut session, a, 0.010);
    let shared = reads(&session, b);
    assert!(session.committed_doc().var_name(shared).is_none());
    let before = session.history().len();
    let accept = |name| SessionOp::SetSlotVariable {
        node: a,
        slot: SlotId::Distance,
        var: shared,
        name,
    };
    let refused = session.perform(accept(None));
    assert!(
        matches!(
            &refused.refusal,
            Some(Refusal::Edit(edit))
                if matches!(**edit, EditError::SharedVarNeedsName { ref var } if var.id() == shared)
        ),
        "an unnamed offer accepted with no name refuses, naming it: {:?}",
        refused.refusal
    );
    assert_ne!(reads(&session, a), shared, "nothing moved");
    assert_eq!(session.history().len(), before);

    let name = VarName::from_static("depth");
    let accepted = session.perform(accept(Some(name.clone())));
    assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
    assert_eq!(reads(&session, a), shared, "a and b read one variable");
    assert_eq!(session.committed_doc().var_name(shared), Some(&name));
    assert_eq!(session.history().len(), before + 1, "one step");
}

/// **Accepting a named offer renames nothing** (VR2: a name is given to
/// share an unnamed variable): a name carried for `w`, which has one,
/// refuses `OfferIsNamed`, and `w` keeps its name and the slot its read.
#[test]
fn a_named_offer_takes_no_second_name() {
    let (mut session, a, _b, w, _k) = two_extrudes();
    typed(&mut session, a, 0.012);
    let minted = reads(&session, a);
    let refused = session.perform(SessionOp::SetSlotVariable {
        node: a,
        slot: SlotId::Distance,
        var: w,
        name: Some(VarName::from_static("width")),
    });
    assert!(
        matches!(&refused.refusal, Some(Refusal::OfferIsNamed(var)) if var.id() == w),
        "{:?}",
        refused.refusal
    );
    let doc = session.committed_doc();
    assert_eq!(
        doc.var_name(w).map(VarName::as_str),
        Some("w"),
        "w keeps its name"
    );
    assert_eq!(reads(&session, a), minted, "and the slot its read");
}

/// **Two slots that share a variable are made two by an entry at
/// either** (VR2: a shared variable is named, and a slot reading a named
/// variable is driven by it): a drag at either is refused, naming the
/// variable, and moves nothing; a value typed there, as a number or as a
/// written quantity, makes it its own, and the other keeps the variable.
#[test]
fn a_shared_slot_is_made_its_own_by_an_entry() {
    let number = |node| SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.020),
    };
    let quantity = |node| SessionOp::SetSlotExpression {
        node,
        slot: SlotId::Distance,
        text: "20 mm".to_owned(),
    };
    let doors: [(&str, &dyn Fn(RecipeNodeId) -> SessionOp); 2] =
        [("a number", &number), ("a written quantity", &quantity)];
    for (door, entry) in doors {
        let (mut session, a, b, _w, _k) = two_extrudes();
        typed(&mut session, a, 0.010);
        let shared = reads(&session, b);
        let name = VarName::from_static("depth");
        let accepted = session.perform(SessionOp::SetSlotVariable {
            node: a,
            slot: SlotId::Distance,
            var: shared,
            name: Some(name.clone()),
        });
        assert!(accepted.refusal.is_none(), "{:?}", accepted.refusal);
        assert_eq!(reads(&session, a), shared, "a and b read one variable");

        let refused = session.perform(SessionOp::BeginGesture {
            node: a,
            slot: SlotId::Distance,
        });
        let named: Option<Vec<_>> = match &refused.refusal {
            Some(Refusal::DrivenByExpression { variables, .. }) => {
                Some(variables.iter().map(|var| var.name().cloned()).collect())
            }
            _ => None,
        };
        assert_eq!(
            named,
            Some(vec![Some(name.clone())]),
            "a drag at a shared slot is refused, naming depth: {:?}",
            refused.refusal
        );
        assert_eq!(reads(&session, a), shared, "nothing moved");

        let own = session.perform(entry(a));
        assert!(own.refusal.is_none(), "{door}: {:?}", own.refusal);
        assert_ne!(reads(&session, a), shared, "{door}: a reads a new variable");
        assert_eq!(
            reads(&session, b),
            shared,
            "{door}: b keeps the one it read"
        );
        assert_eq!(
            session.committed_doc().free(shared).map(FreeVar::dim),
            Some(Dimension::Length),
            "{door}: and it still holds b's depth"
        );
    }
}

/// **A name is stored only on commit, and naming moves no reader**
/// (VR2): the kernel mints none, so the typed variable is unnamed until
/// `RenameVar` lands.
#[test]
fn a_name_is_stored_only_when_committed() {
    let (mut session, a, _b, _w, _k) = two_extrudes();
    let var = reads(&session, a);
    assert!(session.committed_doc().var_name(var).is_none());
    let name = VarName::from_static("depth");
    let named = session.perform(SessionOp::RenameVar {
        var,
        name: Some(name.clone()),
    });
    assert!(named.refusal.is_none(), "{:?}", named.refusal);
    let doc = session.committed_doc();
    assert_eq!(doc.var_name(var), Some(&name), "stored on commit");
    assert_eq!(reads(&session, a), var, "naming moves no reader");
}

/// **A variable that has a name is renamed, and a name another holds
/// is refused by the edit door** (VR2): `w` renamed `width` keeps its
/// id and its value; renamed `k`, taken, it is refused typed, naming
/// the holder, commits nothing and keeps `width`.
#[test]
fn a_named_variable_is_renamed_and_a_taken_name_is_refused() {
    let (mut session, _a, _b, w, k) = two_extrudes();
    let width = VarName::from_static("width");
    let renamed = session.perform(SessionOp::RenameVar {
        var: w,
        name: Some(width.clone()),
    });
    assert!(renamed.refusal.is_none(), "{:?}", renamed.refusal);
    let doc = session.committed_doc();
    assert_eq!(doc.var_name(w), Some(&width), "the new name is w's");
    assert_eq!(doc.var_named("w"), None, "and the old one is no one's");
    assert_eq!(doc.var_named("width"), Some(w), "the id is kept");

    let steps = session.history().len();
    let taken = session.perform(SessionOp::RenameVar {
        var: w,
        name: Some(VarName::from_static("k")),
    });
    match taken.refusal.as_ref() {
        Some(Refusal::Edit(error)) => match error.as_ref() {
            EditError::VarNameTaken { name, holder } => {
                assert_eq!(name.as_str(), "k");
                assert_eq!(holder.id(), k, "the refusal names the holder");
            }
            other => panic!("expected the name-taken refusal, got {other:?}"),
        },
        other => panic!("expected the edit door's refusal, got {other:?}"),
    }
    assert!(taken.committed.is_empty(), "a refusal commits nothing");
    assert_eq!(session.history().len(), steps, "and mints no history");
    assert_eq!(session.committed_doc().var_name(w), Some(&width));
}

/// A declared `d`, defined as `w * 2.0`.
fn with_defined(session: &mut DocSession) -> VarId {
    let declared = session.perform(SessionOp::DeclareVar {
        name: VarName::from_static("d"),
        value: FreeVar::continuous(Dimension::Length, 0.0),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let d = common::var_of(session.committed_doc(), "d");
    let defined = session.perform(SessionOp::SetVariableText {
        var: d,
        text: "w * 2.0".to_owned(),
    });
    assert!(defined.refusal.is_none(), "{:?}", defined.refusal);
    assert!(session.committed_doc().free(d).is_none(), "d is defined");
    d
}

/// **`range?` on a defined variable, and on an absent one, is refused
/// by the kernel's admission door in its own words**, and the control
/// greys with the same value before the click. The two are told apart:
/// a defined variable's refusal names what to certify instead.
#[test]
fn range_on_a_defined_or_absent_variable_is_refused_by_the_kernels_admission() {
    let (mut session, _a, _b, w, _k) = two_extrudes();
    let d = with_defined(&mut session);
    let absent = pncad::document::VarId::new(0, 0x0123_4567_89ab_cdef);
    // A run already in flight, so the refusals below are seen to clear
    // nothing as well as to set nothing.
    let started = session.perform(SessionOp::ProveRange {
        target: RangeTarget::Variable { var: w },
    });
    assert!(started.refusal.is_none(), "{:?}", started.refusal);
    for (var, says) in [
        (d, "certify the variables that formula reads instead"),
        (absent, "there is no axis to certify over"),
    ] {
        let target = RangeTarget::Variable { var };
        let greyed = session.range_refusal(&target).expect("the control greys");
        let refused = session
            .perform(SessionOp::ProveRange { target })
            .refusal
            .expect("and the click is refused");
        assert_eq!(
            refused.to_string(),
            greyed.to_string(),
            "one door, one sentence"
        );
        assert!(
            matches!(
                &refused,
                Refusal::Range(refusal)
                    if match **refusal {
                        pncad::analysis::RangeRefusal::ParamIsDefined { .. } => var == d,
                        pncad::analysis::RangeRefusal::NotAContinuousParam { .. } => var == absent,
                        _ => false,
                    }
            ),
            "{refused:?}"
        );
        assert!(refused.to_string().contains(says), "{refused}");
    }
    assert_eq!(
        session.range().map(|reading| reading.target.clone()),
        Some(RangeTarget::Variable { var: w }),
        "a refused run neither sets a reading nor clears the one in flight"
    );
}

/// **The add-variable form's exists-notice reads a defined variable as
/// holding its name**, at its kind's dimension — the declare door
/// refuses the name either way (`EditError::VarNameTaken`).
#[test]
fn the_exists_notice_reads_a_defined_variable_as_holding_its_name() {
    let (mut session, _a, _b, w, _k) = two_extrudes();
    let d = with_defined(&mut session);
    let doc = session.committed_doc();
    assert_eq!(
        props::named_variable(doc, &VarName::from_static("d")),
        Some((d, Dimension::Length))
    );
    assert_eq!(
        props::named_variable(doc, &VarName::from_static("w")),
        Some((w, Dimension::Length))
    );
    assert_eq!(props::named_variable(doc, &VarName::from_static("q")), None);
}

/// **A constant draws no offer and is never offered** (D10, VR8, G4):
/// a slot typed a lone `0` reads the constant zero, which draws no
/// offer though a declared length of zero equals it; and a slot typed
/// `0 m` is offered that declared length, never the constant.
#[test]
fn a_lone_zero_draws_no_offer_and_is_never_offered() {
    let (mut session, a, b, _w, _k) = two_extrudes();
    let declared = session.perform(SessionOp::DeclareVar {
        name: VarName::new("o").expect("a name"),
        value: FreeVar::continuous(Dimension::Length, 0.0),
    });
    assert!(declared.refusal.is_none(), "{:?}", declared.refusal);
    let o = common::var_of(session.committed_doc(), "o");
    let zero = session.perform(SessionOp::SetSlotExpression {
        node: b,
        slot: SlotId::Distance,
        text: "0".to_owned(),
    });
    assert!(zero.refusal.is_none(), "{:?}", zero.refusal);
    let constant = reads(&session, b);
    assert!(
        session.committed_doc().lowers_to_constant(constant),
        "a lone 0 is the constant"
    );
    assert!(
        props::offered_for(session.committed_doc(), constant).is_empty(),
        "the constant draws no offer, though `o` equals it"
    );
    typed(&mut session, a, 0.0);
    let offers = offered(&session, a);
    assert!(
        offers.contains(&o) && !offers.contains(&constant),
        "a typed 0 m is offered {o:?}, and not the constant {constant:?}: {offers:?}"
    );
}

/// **A pose's angle is offered only free variables of its value** (the
/// spec's tilted-seat row): the block's own xy plane spun 15° about
/// its x axis holds its 15° as a written angle, offered the declared
/// free `a` of 15° and not `c`, defined as `turn/24`, a constant of the
/// same value.
#[test]
fn a_spins_angle_is_offered_only_free_values() {
    use editor_core::test_support::{ang, len};
    use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
    use pncad::document::{Formula, Operand, VarDecl, VarDef};
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui-spin-offer", tol);
    let (doc, profile) = common::inserted(&doc, common::square(0.04), tol);
    let (doc, block) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let tilt = 15.0_f64.to_radians();
    // The block's own xy frame, read off its geometry.
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::from(block),
        &pncad::geom_core::RigidMotion::identity(),
        tol,
    );
    let through = |role| RoleRead::through(frame.clone(), role);
    let (mut doc, split) = common::inserted(
        &doc,
        Node::Split {
            target: Operand::output(block, 0).into(),
            tool: Operand::Pose(Box::new(PoseDef::Spin {
                pose: through(PoseRole::Xy),
                about: through(PoseRole::X),
                by: ang(tilt),
            }))
            .into(),
        },
        tol,
    );
    for (name, def) in [
        (
            "a",
            VarDecl::Free(FreeVar::continuous(Dimension::Angle, tilt)),
        ),
        (
            "c",
            VarDecl::defined(Formula::turn_over(24).expect("a 24th of a turn")),
        ),
    ] {
        doc = pncad::document::apply(
            &doc,
            &DocEdit::DeclareVar {
                name: VarName::new(name).expect("a name"),
                def,
            },
            tol,
        )
        .expect("declares")
        .doc;
    }
    let (a, c) = (common::var_of(&doc, "a"), common::var_of(&doc, "c"));
    let Some(Node::Split { tool, .. }) = doc.node(split) else {
        panic!("the split");
    };
    let Some(VarDef::Pose(PoseDef::Spin { by, .. })) = doc.var(tool.read).map(|v| v.def()) else {
        panic!("a spun plane");
    };
    assert_eq!(
        props::variable_value(&doc, c),
        props::variable_value(&doc, *by),
        "premise: turn/24 is 15° at the bits"
    );
    let offers: Vec<VarId> = props::offered_for(&doc, *by)
        .into_iter()
        .map(|offer| offer.var)
        .collect();
    assert_eq!(offers, vec![a], "only the free 15° is offered");
}
