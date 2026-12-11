---
id: persist-err-projects-fourteen-arms-through-a-fifteen-slot-positional-tuple
kind: issue
title: pncad-py — persist_err is a 319-line function projecting 14 arms through a 15-slot positional tuple, where a transposed pair is invisible
status: closed
closed: 2026-12-05
opened: 2026-09-15
priority: P1
cost: M
---


## Finding

Found in the S415 style review (2026-09-15), reading `py/doc.rs` for
the tag-minting class.

`crates/pncad-py/src/py/doc.rs`'s `persist_err` is **319 lines**. It
destructures `PersistError`'s arms and binds a **15-element
positional tuple** — `(variant, message, node, param, path, …)` — one
`match` arm per refusal, **13 `E::` arms**, and fills the slots an arm
does not carry with **171 calls to `none()`**.

The defect is not the length. It is that **every field is identified
by its POSITION in a 15-tuple**, so two adjacent slots of the same
type transposed in one arm is:

- invisible to the compiler — both are `Py<PyAny>`;
- invisible to a reviewer — the arm is a column of `none()` calls and
  the eye cannot count to the eleventh;
- invisible to the tag guard — `variant` is still right;
- visible only to a Python caller reading a payload attribute that
  holds another attribute's value.

**Its own sibling solves this.** `edit_fields`, thirty lines above in
the same file, projects the same shape through **named** fields, and
the `#[derive]`d payload structs in `crate::edit_payload`,
`crate::check_payload` and `crate::mate_payload` all do the same. So
this is not a missing idiom; it is one door that did not take the
idiom the file already has.

## Where to look

- `crates/pncad-py/src/py/doc.rs` — `persist_err` (the tuple and the
  match), `edit_fields` (the shape it should have).
- `crates/pncad-py/src/edit_payload.rs`, `check_payload.rs`,
  `mate_payload.rs` — the named-field precedent.

## Second sighting (PORT-DIMS-1, 2026-09-15)

PORT-DIMS-1 added a fourteenth `E::` arm to this match
(`PersistError::Dimension`, the load door's structured refusal), so the
count in this row's title is now **14 arms** and the `none()` column is
longer by one arm's worth. Nothing about the new arm is wrong — it fills
three of the fifteen slots and the Python suite reads all three back —
but writing it was exactly the experience this row describes: the arm is
a column of twelve `none()` calls with `word(...)`, `int(...)`,
`int(...)` at positions 1, 11 and 12, and the only way to get them right
was to count the tuple's binding list by eye against a sibling arm.

That is the second cost recorded on this door rather than the first, and
it is the argument for the named-field lift above: a door that grows an
arm per kernel refusal will keep growing, and each new arm pays the same
counting tax at the same invisibility.

## 2026-11-17 — the tuple shrank by one arm and one slot

`the-save-format-drops-its-edit-log` (doctail) removed
`PersistError::EditReplay`, whose arm was the only one to fill the
`index` slot, so that slot and the Python `PersistError.index`
attribute went too. `persist_err` now projects 13 arms through a
14-slot positional tuple. The defect this row describes, a field
identified only by its position, is unchanged. The counts in the title
are stale, and the id is kept.

- 2026-12-05 — closed by PR 8477: `persist_err` projects a named-field `PersistPayload` (`crates/pncad-py/src/persist_payload.rs`); no transposition was found among the 14 arms. Style review on Opus; fix pass taken. Wider tuples filed as `seven-more-pncad-py-doors-project-through-wide-positional-tuples`. (BIND orchestrator)
