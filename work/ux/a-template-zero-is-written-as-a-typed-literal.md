---
id: a-template-zero-is-written-as-a-typed-literal
kind: issue
title: A GUI-created default zero is written as a typed 0 m literal, so under G4 every same-value offer takes it
status: open
opened: 2026-12-13
priority: P2
cost: M
design: true
---


Found by the 9033 fix pass (`ux/editing`, head cb8e63049d). Its review
asked that a fresh document's default zeros offer nothing.

**What happens.** The profile editor writes the zeros it creates, such
as a template circle's centre, as typed `0 m` literals. G4 says a typed
value is the person's, so a typed `0 m` is offered as "same value as"
every other zero. That is the noise
`same-value-as-offers-every-coincidence` describes, minted by the
editor rather than typed by anyone.

**Why the fix pass left it.** It tried writing defaults as the constant
zero, and five profile-editor tests went red. A constant cannot be
dragged, and `SetSlotUnit` refuses it (`NotALiteral`). A sound fix
needs two things:
- the creation path writes constants (or a literal marked as the
  editor's own);
- the editor edits such a value as a literal, turning it into one on
  the first drag or unit change.

That is a representation choice, which is why this row is `design`.
It sits beside `same-value-as-offers-every-coincidence`, which it
should be weighed with.

**Delta review of 9033 (2026-12-13).** Every zero the GUI writes is a
literal: templates, the plate's corners, and a typed `0`. 9033's
second round fixes the typed `0` at the slot doors and placement
values: a lone `0` typed there writes the constant zero, as GUI-DESIGN
G4 and DESIGN `[variables.literals]` say. **Profile fields are not
fixed.** A lone `0` typed in a profile editor field still writes
`0 m`, a literal (`crates/viewer/src/pane/profile.rs:279`, found by
9033's second delta review). Fixing it needs the profile editor to
edit a constant as a literal, which is this row's question, so the
profile case waits for this row. Its test,
`a_profile_field_typed_zero_is_the_constant_and_draws_no_offer` (PR
9033), is `#[ignore]`d with this row as its reason; un-ignore it when
this row lands. Default zeros stay a known violation of
`crates/viewer/README.md:78` ("a default `0` is never the one
offered") until this row lands. The interim fix the reviewer
suggested, never offering a zero-valued variable, was not taken. It
would also suppress a typed `0 m`, which G4 makes the person's own.

## Read 2026-12-26 (nothing run)

Where is the typed `0` in a profile field written now? In `held_field`
(`crates/viewer/src/pane/profile.rs`): its `HeldAct::Number` arm calls `props::typed_literal`, with a
comment naming this row. The ignored row is in `crates/viewer/src/app.rs`.
Would a constant draw an offer? No, on either side: `props::offered_for` returns nothing for a
variable that `lowers_to_constant`, and leaves such variables out of what it offers. So writing
constants is enough for the offers, and `offered_for` needs no change.
Does a constant zero still refuse a unit? Not at a committed slot: `props::slot_literal` now
admits it (`Formula::literal_or_zero`), and `slot_unit_edit` writes a literal in the unit chosen.
The `NotALiteral` above is therefore likely out of date there; a drag of one was not traced.
