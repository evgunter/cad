---
id: a-floor-decided-zero-beside-a-definite-far-row-bisects-to-the-budget-though-no-box-settles-it
kind: issue
title: decide_across refuses a floor decided Zero beside a definite far row as curable, so a drive bisects to its budget where no narrower box can answer
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: E
---


Found by the review of PR 9853 (BOXFINISH's corner gap), on a door that
PR no longer adds; `geom_core::k_stats::decide_across` has the same
property. Its case here is read from the code, not run.

`decide_across` reads a datum across `± swing`: the far row,
`|datum| + swing`, then the floor, the bracket's reading nearest the flip.
Where the far row is definite and the floor is decided Zero, the refusal is
the gate's rejection, whose `terminal_sliver` is `false`
(`k_stats::gate_rejection`'s kind). But a far row decided past the band over
a box is past it at every member, and a floor decided within the zero band
is within it at every member. So every sub-box refuses the same way, and a
drive bisects such a leaf to its budget where it could refuse at once. On
the review's grid for the twin door (two ends decided Zero and Positive),
all 928 straddling boxes straddled on every sub-box.

It is a cost and a word, not a wrong answer: the refusal is right either
way.

**What done is.** That refusal marked terminal where both rows are decided
over the box, and a drive that refuses such a leaf without bisecting; or
the reason it must stay curable.

## Closed (2026-12-24, tracker clean-up): merged into `a-gate-rejection-of-a-decided-enclosure-bisects-to-budget`

Both are one fact on one mint: `k_stats::gate_rejection` leaves `terminal_sliver` false on a reading that no sub-box can change, so a drive bisects to its budget. One change marks it.
