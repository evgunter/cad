---
id: a-profile-edit-that-fails-lands-anyway
kind: issue
title: a profile change that makes the profile invalid lands and takes the part off the screen, and a failed profile draws nothing
status: open
opened: 2026-12-12
priority: P1
cost: M
design: true
---

## Finding

Driven: add a circle to an extruded plate's profile and type its x
before its radius. The circle crosses the outline, the profile fails at
evaluation, and the plate vanishes until the next field is typed.

Ev asked on PR 6388 for live edits that do not apply "if the result
isn't valid". `DocSession::edit_profile_report` asks only the document's
edit door, which checks that the steps form a legal sequence. Crossing
loops, fillets that do not fit and reversed corners are found later, so
they land. The placement editor already judges a change on a scratch
copy (`DocSession::bundle_judged`, `Refusal::PlacementFails`).

A profile that has failed in the document (a variable moved, a script, a
file) draws nothing once its editor is closed: `sketch::drawing` gives
`None` for a profile with no value.

## Design

The README's "Undo reaches what was done while creating, and edits land
live" and stand-in paragraphs, and GUI-DESIGN GQ2, state it. Notes for
the units:

1. **Hold and lifetime, one unit.** `SessionOp::EditProfile` judges as
   `SetBundle` does, evaluating only the profile and what it reads,
   against the memo. It holds on the profile's own `Failed`, not on
   `Poisoned`. The held draft is drawn from that evaluation.
   `Drafts::profile_edit` is one `Option` and becomes one per node;
   `offer::Offer` is shared with the placement editor, so the rules hold
   for both. `ProfileEdit::settles` re-offers only on a change to the
   draft, so a committed document change must re-judge. Undo order needs
   each `Mark` to carry the history state it was made over
   (`undo_pending` goes first today). `Refusal::nothing_to_step` reads
   only the history, so Undo looks disabled on a fresh file that has a
   draft to take back. An anonymous literal moved from elsewhere should
   rebase the draft, as `ProfileEdit::rewritten` does for units.
2. **A failed profile draws its loops**, kept by the evaluation beside
   the refusal rather than replayed in the viewer. `NodeErrorKind::site`
   is empty for profile refusals; the two `SegmentRef`s of
   `ProfileError::NonSimple` are enough to light first.

Not in this row: dragging a variable through an invalid range. Until the
drag is released the document has not changed, so the committed picture
should stay drawn with the failing loops over it. Drive it first, then
file it.
