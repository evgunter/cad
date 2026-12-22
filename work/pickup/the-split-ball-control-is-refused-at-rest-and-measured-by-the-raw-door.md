---
id: the-split-ball-control-is-refused-at-rest-and-measured-by-the-raw-door
kind: issue
title: Since PR 7941 sphere_face_flips' split-ball control is refused at rest while the raw door measures it, red at every seed and every ε row
status: closed
opened: 2026-12-05
priority: P1
cost: E
closed: 2026-12-14
branch: pickup/split-ball-control
pr: 9296
---


## Finding

`sweep`'s `sphere_face_flips_are_refused` has a fixed-fixture control
beside its search: a unit ball split at its equator and meridians
(`split_meridians_at_equator`, `split_faces_at_equator`), and the double
cover split the same way. Each is finished (`topo::finish`) and measured
at the door, and the row asks that the two agree. Since PR 7941 ("tier 3
checks maximal faces") the split ball is refused at rest and the raw door
(`topo::test_support::measure_unvalidated`) still measures it:

    split ball: tier 3 passes = false, the door measures = true

The control draws nothing from the fuzz seed, so this is red at every
seed. The nightlies of 2026-12-03, 12-04 and 12-05 show it at five
different seeds, at default ε and at 1e-6. GREEN's probe on its branch shows it
at 1e-12 too (run 47583099965). EMBEDCHART's PR 8049 first
saw it and read it as one seed (GREEN's row
`a-sphere-face-flip-at-one-seed-is-refused-by-tier-3-and-measured-by-the-door`,
closed by GREEN's `green/sweep-pins`).

**Bisected** on first-parent merges of main with `probe.yml`, default ε:
the row passes at `3a83e08114` (PR 8043, run 47580139706, which is red
on `review_curved` alone) and fails at `641b6f38f1` (PR 7941, run
47581085514).

**Not traced**: which finding the finish raises. PR 7941 adds check 12,
which refuses faces the merge would join, and the equator- and
meridian-split ball is such a body, so check 12 is the likely one. That
would make this the same class as
`check-12-on-curved-pairs-refuses-hand-split-curved-fixtures-and-a-torus-lens`
(closed): a hand-split curved fixture that the row reads as valid at rest.
This row was missed there because it is reached only by the fuzzer's file.

**Why P1**: the cause is not traced, and a tier-3 refusal of a sound
body may be a wrong refusal. If it traces to the fixture (check 12
refusing a hand-split ball, as intended), this drops to P3.

## Owed

Resolve the control by its subject, as PR 7941 resolved its siblings.
Either read the split ball at construction state and assert the finish
refuses it for check 12 alone, or retire the split ball's half of the
control. Then remove the pin.

**The pin**: GREEN moved the control out of the search into its own row,
`sphere_face_flips_are_refused::a_split_ball_and_a_split_double_cover_read_alike_at_tier_3_and_the_door`.
It is held with `test_utils::pinned_red` at every ε row (default, 1e-6
and 1e-12, each measured), and stops on exactly this one failure. The search
(`every_sphere_face_flip_is_refused_and_named`) runs unpinned.

Reproduce: on main, `cargo nextest run -p sweep -E
'test(=sphere_face_flips_are_refused::a_split_ball_and_a_split_double_cover_read_alike_at_tier_3_and_the_door)'`
passes while the failure stands (the pin holds it); with the
`pinned_red::row` wrapper removed it fails on the line above. Before
this branch merges, the same failure is the closing assertion of
`every_sphere_face_flip_is_refused_and_named` at any seed.

## Closed (2026-12-14, PR 9296)

Traced: the finish refuses the split ball for check 12 alone, one `MergeableFacesAtRest` at the single edge the merge glues (`3v1`). The double cover is refused for `SeamRegionOvercovered`, and the merge glues nothing there. So this was the hand-split-fixture class (check 12 refusing as intended), not a wrong refusal, as the row foresaw.

Resolved as PR 7941 resolved its siblings, reading (b): the control reads tier 3 beside check 12 (`common::latitude_seam::but_check_12`, which asserts check 12's findings are exactly the merge's glued edges). It also asserts the split ball is valid at rest but for check 12. The door's parity with tier 3 over the seam regions is the row's subject and is unchanged. The pin is gone, and the row passes at the default ε, 1e-6 and 1e-12.
