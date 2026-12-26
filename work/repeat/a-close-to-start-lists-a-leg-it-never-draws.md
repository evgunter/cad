---
id: a-close-to-start-lists-a-leg-it-never-draws
kind: issue
title: The close to Start lists a Leg role, but the schedule never fills one
status: parked
opened: 2026-12-07
priority: P2
cost: E
blocked_on: [the-four-fillet-verbs-and-their-arrival-states-retire]
---

Found by the implementer of `no-test-compares-two-namers` (PR 8696).

`RoleList::of` (`crates/profile/src/structure.rs` ~445) gives `Verb::CloseTo` the role list `Leg`, and names README N1's role list says the same ("the close to `Start`, whose leg is the seam"). But `to(Start)` closes only a seam fillet: the side it ends is the fillet's run in, and the walk's schedule fills no `{close, Leg}` (see `a_fillet_at_a_corner_renames_no_other_steps_piece`'s `legs_named`, which had to exempt it).

So the piece door accepts `{close, Leg}` as a name that no program draws. A selection spelled that way resolves Vanished at every value, instead of being refused as a role the verb lacks.

What to settle:
- Does `CloseTo` belong with the binders (no role), as the schedule says?
- N1's sentence needs correcting in either case. It is ratified text, so if the fix moves the role list, the correction lands with the code that moves it.
- Check the authoring surfaces' generated accessors (`.leg` on a close handle in pncad-py) and the GUI.
