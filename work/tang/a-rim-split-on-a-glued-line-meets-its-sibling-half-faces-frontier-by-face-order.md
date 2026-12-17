---
id: a-rim-split-on-a-glued-line-meets-its-sibling-half-faces-frontier-by-face-order
kind: issue
title: A rim split on a glued line in one half-face of a two-face wall meets the sibling half-face's frontier, so a rod in a bore refuses at half its turns by face order
status: open
opened: 2026-12-01
priority: P2
cost: M
---


Filed by `tang/glued-locus-touch` (PR 7936), from its second review's MAJOR-1.

## The pose

`sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`
`a_rod_in_a_bore_answers_by_the_turn_of_its_touching_ruling`: a rod
`r = 0.5` seated in the bore `r = 1` of a revolved tube, touching along a
ruling, at thirty turns of that ruling. The union:
- builds at turns 0 and 15 (a seam on the ruling);
- builds at turns 16 to 29, every op at its closed form (∪ the two solids
  with the walls' face–face record and an edge–face record of each rim,
  each ∖ its operand, ∩ empty);
- refuses `CurvedPierceUnsupported` at turns 1 to 14.

## The trace (the reviewer's)

The crossing layer reads the bore rim's touch off the glued line
(`boolean/reduce.rs` `touch_on_glued_locus`) against the rod's
half-face it reads first, and splits the rim there. The fragment's end,
now on the carrier, is then read against the sibling half-face of the
rod's wall through the covered arm's endpoint posture
(`Placement::declared`). There it keeps the frontier and refuses. Which
half-face is read first depends on the face order, so the answer
depends on the turn: the same pose at the mirrored turn builds.

## Owed

A rim's touch split on a glued line in one half-face should read as
that half-face's alone, the sibling placing the minted end `Elsewhere`
as it places any end outside its trim. Every turn should then build as
16 to 29 do. The pin's 1-to-14 refusals turn when this lands.
