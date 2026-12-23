---
id: two-near-tangent-slivers-spend-the-whole-pair-budget-and-the-test-skips-them
kind: issue
title: Two of the eight near-tangent slivers spend the whole pair budget and refuse, and their test skips a refused pose
status: open
opened: 2026-12-23
priority: P1
---


## Finding

`sweep::all a_rigid_turn_keeps_a_slivers_volume::a_turned_sliver_validates_and_measures_its_own_volume` is green, and two bodies in it are refused that main builds. `crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs:81` notes a pose whose split is refused and goes on, and the floor at `:132` asks for one turned sliver of the eight. So the test names no refusal and cannot tell one lost pose from seven.

Measured at 448036c907 with main merged and a counter in the gate, optimized, the test alone (868 s):

- Of the 21 asks of the at-rest gate, two end not embedded. Both are bodies of 3 faces, both spend all 65,530 splits of the pair budget, and together they take 660 s (418 s and 242 s).
- The other 19 embed, the dearest in 24 s.

**Not checked:** which two poses they are, and which pair spends the budget. The two thinnest poses are `ψ = 3e-6` (`:58`, `:59`), and there are exactly two of them. On the gate before that branch, five 3-face bodies spent the budget on the pair `3v1` cylinder against `9v3` plane.

The slivers are valid bodies, so the refusals are wrong.

## Fix

Name the two poses and the pair, read what a cell there refuses for, and part it. Then raise the floor to all eight poses, so that a pose lost again is red.
