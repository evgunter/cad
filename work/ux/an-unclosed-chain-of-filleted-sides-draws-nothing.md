---
id: an-unclosed-chain-of-filleted-sides-draws-nothing
kind: issue
title: An unclosed chain of filleted sides, its last fillet pending, previews as a refusal and draws nothing
status: closed
opened: 2026-12-14
priority: P1
cost: M
branch: ux/unclosed-chain
pr: 9791
closed: 2026-12-23
---

A profile written side by side (each side `at` a point, `head at angle`,
then `fillet`), and not yet closed, previews as a refusal and draws
nothing at all: no side, no number, no row a click can open. Three
sides (nine steps) refuse `Transition { step: 9, state: Open, verb: None }`.
All four sides, before the close is written, refuse the same way at step 12.
The fourth review's
`every_mapped_leg_lies_on_its_own_steps_geometry`
(`crates/viewer/src/sketch.rs:5644`) lists both cases under
"draws nothing".

It does not come from the profile-rows branch. The ladder that decides
it is the merge base's: `prefix_loop` (`crates/viewer/src/sketch.rs:2140`),
`drew_only_its_leg` (`:2212`) and `replay_provisionally_closed` (`:2033`).
The branch only makes them keep the replay record. The chain is
unfinished, so the preview asks the provisional close. A close after a
pending fillet completes that fillet against a leg nobody wrote, so
`drew_only_its_leg` refuses it by design. Every shorter prefix ends on
the pending fillet or on a side with a heading and no end. A close from
either re-trims something the author wrote, so `prefix_loop` finds no
prefix, and `preview_replayed` returns the refusal (`:1828`).

So while a person writes the commonest rounded outline, the viewport
stays empty until the last step closes it. A drawing for this case
could show the sides as far as their written anchors, and the fillets
whose both sides are written, leaving the pending one and the close
undrawn. That is a design choice for the preview's ladder, not a
one-line fix.
