---
id: set-constraints-takes-one-held-id-twice
kind: issue
title: SetConstraints takes a bundle that writes one held constraint id twice, admits only the first of the two, and leaves a document that save refuses
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading; not run.

`DocEdit::SetConstraints` keeps the id of a constraint that the placement
already holds. `mint_bundle` (`crates/editor-core/src/edit.rs`) decides that
with `held.contains(&c.id)` for each constraint alone, so a bundle that gives
two constraints the same held id `X` keeps both as `X`. Nothing in
`add_constraints` asks whether an id repeats.

- `admit_written_constraint` finds the constraint by id, so it asks the first
  `X` twice and the second never: a second mate whose `on` reads another copy,
  or whose two poses differ in kind, is written without its admission.
- The document does not save: the load's check refuses a constraint id held
  twice as `ConstraintNotMinted` (`crates/editor-core/src/persist/check.rs:2535`),
  whose doc says that no edit mints one.

No caller in the repo is known to write such a bundle; the edit is public, so a
script can. The fix is a refusal in `add_constraints`, or a fresh id for the
second.
