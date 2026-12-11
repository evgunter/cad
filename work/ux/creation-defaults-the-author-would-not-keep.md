---
id: creation-defaults-the-author-would-not-keep
kind: issue
title: creation gestures fill in values the author would not keep (Ev's rule: no default unless people keep it)
status: open
opened: 2026-12-10
priority: P1
cost: M
design: true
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

## The design question

What a creation looks like before its required numbers are given.
Two shapes:

1. **The form asks first.** The node is not inserted until its
   required fields are filled (the rectangle asks for width and
   height, the extrude for its distance); a blank field says what it
   waits for.
2. **The node exists unfinished.** It is inserted with empty slots and
   evaluates to a typed "waiting for distance" status (not a failure,
   not red), and the slot is focused.

(2) matches the current insert-then-edit flow and the Properties-rows
-as-the-editor design; (1) matches a conventional CAD dialog. Either
way the path editor's "new step" becomes a row whose numbers are blank
and focused rather than filled. Weigh with designers before a lane
takes it.
