---
id: creation-defaults-the-author-would-not-keep
kind: issue
title: creation gestures fill in more than a minimal sensible default: a whole sample part, a four-step square, a step that need not be valid
status: dispatched
opened: 2026-12-10
priority: P1
cost: M
branch: ux/minimal-defaults
---

## The rule (Ev, in chat, 2026-12-10)

"These defaults should go away, and in general things shouldn't have
defaults unless users are likely to actually want to keep them."

## Where the viewer invents values today

Driven through a new document (`New…`, `Add feature`, `New profile`):

- **Path loop** — `Add path loop` writes a 10 mm square, `at` plus four
  `line_to` rows (`crates/viewer/src/drafts.rs:1857`), which the author
  deletes row by row before writing their own (Ev: "a path profile
  opens with some arbitrary thing in it that you have to delete").
- **A new path step** — `+` on a row and picking a verb fill in
  `sketch::fresh_step` / `fresh_step_at`'s numbers
  (`crates/viewer/src/sketch.rs:76`): 10 mm legs, 1 mm fillets, a
  `(1, 0)` heading. Ev: "if you add a new segment to a profile, it
  also has weird defaults". What it breaks is
  `adding-a-path-step-breaks-the-profile`.
- **Rectangle / circle loops** — 2.5 mm squares and radii in an empty
  profile (`drafts.rs:1845`–`1856`), drawn filling the viewport with
  nothing to show their size (`the-viewport-has-no-scale-or-orientation`).
- **Extrude** — 10 mm (`distance = 0.01 m`).
- **Blend** — `Commit blend` creates the fillet at radius 1 mm
  without asking (`radius = 0.001 m` on the committed node).
- **Revolve** — the axis is placed one profile-width clear of the
  profile, rounded outward (`origin x = -0.12 m` for an 80 × 50 mm
  rectangle), so the default result is a ring; an author revolving a
  half-section wants the axis on the profile's edge.

Some of these may be ones people keep (a full-turn revolve, 360°, is
one). Each needs the rule applied deliberately rather than every
number zeroed: `fresh_step`'s doc says a zero leg is a geometry
refusal, which is exactly why it picks millimetres.

## Ev's ruling (in chat, 2026-12-10)

Some defaults are necessary, because there is deliberately one path
for making a thing and editing it (no parallel create forms), and undo
has to work while a thing is first made, e.g. undoing one added
segment of a path. So a creation inserts a node and the author edits
it. But a default must be **sensible and minimal**: not a whole extra
part to delete (`the-viewer-opens-on-a-sample-part`), not four path
segments where one would do, not a segment that starts at nonzero x
and y, and never one that is not valid where it is put.

## What that asks of each site

- **Path loop**: the smallest valid start, not a square: a **no-op
  row**, as a viewer-only convenience (Ev, in chat, 2026-12-10: "a
  gui-only convenience rather than something in the kernel, though
  that might be kind of gross"). The editor holds a row with no verb
  yet, draws nothing for it, and leaves it out when it lowers the loop
  to the profile program; picking its verb makes it a real step, and
  adding and filling it are each an undo step. The lane's job is
  keeping it from being gross: one row kind the editor owns, never a
  step the document stores.
- **A new path step** (`+`): a no-op row in the same sense, or a step
  that splits the segment it follows at its midpoint, so the loop
  stays valid. Never a fixed `(0.01, 0)` target
  (`adding-a-path-step-breaks-the-profile`).
- **Loops, extrude, fillet**: one small value is acceptable where a
  value is required, but scaled to what is already there (the
  profile's size, the body's edge length) rather than a fixed 2.5 mm
  or 1 mm, and with its field focused so the author types over it.
- **Revolve**: the axis on the profile's own edge, not one profile
  width away.
