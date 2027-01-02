---
id: a-moved-crossing-pose-refuses-its-seed-in-the-crossings-guard
kind: issue
title: A cone's crossing moved off the frame refuses its seed in the crossing's guard at the wider bands
status: closed
opened: 2026-12-18
closed: 2027-01-02
priority: P3
cost: M
---


Filed from PR 9559's fix pass (branch `sectcone/crossing-tangency`).

The graze (the unit 45° cone about `z` and the rod along `x` about `(0, 0, 1)` of radius `1/√2`, crossing at `(0, ±½, ½)`) moved rigidly off the frame settles a count's witness inside the widest cube the certificate may claim about a crossing. Before the fix pass the march let that seed stand outside its own narrower cube, and the carry then read the witness on every arc ending at the node (`CarryError::Desync`, a fault). The march now refuses it, `SsiError::SeedInNode` (a lever, `march::NodeCube::guard`).

Pinned in `crates/geom-brep/tests/cone_pair_section.rs`, every run in both orders:
- `a_turned_graze_carries_or_refuses_its_seed_in_a_node`: turned by `0.7` about `(0.3, −0.7, 0.65)`, with and without the move `(0.4, −0.3, 0.2)`. `SeedInNode` at ε 1e-6 and 1e-9 (the witness about `4.6e-3` from a crossing at 1e-9); carried at 1e-12.
- `moved_grazes_and_lobes_carry_or_refuse_their_seeds_in_a_node`: four further motions of the graze and of the lobes (the rod of radius `½` tangent at `(0, ½, ½)`). At ε 1e-6 the graze under the first three refuses `SeedInNode`; everything else carries, at every band.

The work: carry these poses. Either the certificate claims a narrower cube where a count's witness stands inside its widest (and the march's guard follows it), or the witness is matched to the branch whose arc it lies on rather than to every arc ending at the node.

## Closed

Every pose here is carried since LATHE's PR 12537, which did not set out to: the sweep
reads a ruling's distance from the rod's axis by its mean value too, so it cuts fewer
cells, and its witnesses fall elsewhere, outside the guard. Its review drew 40 random
motions of the graze: 29 refused at 1e-6 with the old reading and 1 at 1e-9, and none
with the new. The guard itself stands as it was, and a seed that did fall in it would
still refuse (`SsiError::SeedInNode`); no pose is known that does at a crossing.

The rows are `a_turned_graze_is_carried_to_its_crossings` and `moved_grazes_and_lobes_are_carried_to_their_crossings` now. At 1e-9 and the least ε both are
pinned on an arc that leaves its node off the node's ray, which is another defect
(`work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`).
