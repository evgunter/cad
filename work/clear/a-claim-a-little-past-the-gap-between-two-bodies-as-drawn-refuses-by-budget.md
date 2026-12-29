---
id: a-claim-a-little-past-the-gap-between-two-bodies-as-drawn-refuses-by-budget
kind: issue
title: At the drawn sizes, a pin nearer to its bore than the claim allows refuses by budget, a pin fatter than its bore included
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by DEMOS giving the tour's clevis its pin (`demos/tour/src/clevis.rs`), 2026-12-26. A bore of radius 0.25 m through two ears, each with its hub 0.375 m deep, and a pin of radius 0.234375 m and 2.25 m long on the same axis, so the gap is 0.015625 m. The claim is `ClearanceBounds::AtLeast(play)` between the two whole bodies, asked by `clearances_at_nominal`: no box, no tolerance. Default ε, `ci-tour` profile.

| pin's radius | claim, in gaps | answer |
|---|---|---|
| as drawn | 0.5 to 0.9999 | Holds, 0.5 s |
| as drawn | 1 | refused, 65,536 pairs, 22 s |
| as drawn | 1.000001 to 3 | refused, 65,536 pairs, 50 to 70 s |
| as drawn | 8 | Violated, by a pair 0.0187 m apart, 15 s |
| as drawn | 16 | Violated, by a pair 0.0175 m apart, 7 s |
| 0.2505 m, 0.26 m, 0.2656 m, so the pin is in the ears' material | 0.5 | refused, 65,536 pairs, 27 to 66 s |

So a claim that holds answers at once, and one that fails by up to three times the gap is never said to fail. The last line is the plainest case: a pin that does not go in, and the document says only that it could not tell.

What was tried:

- **It is not the many faces.** The bore's wall in one ear and one half of the pin's wall, seated by name, hold a claim of the whole gap in 0.5 s, and were still at a claim of 1.000001 gaps after more than two minutes.
- **The sizes matter.** With the pin 2.75 m long, the same pair of walls answers a claim of 1.01 gaps: Violated, by a pair 0.0157 m apart, after 43 s. The bodies still refuse.
- `chain::joint` (`demos/tour/src/chain.rs`), which has the same ratio of gap to radius, answers a claim just past its gap between the two walls quickly (`the_joint_holds_its_whole_gap_and_no_more`). There the pin and the bore have one mid-height. In the clevis each ear stands off the pin's middle.

A guess, not traced: the pair that shows a violation is offered at a cell's middle, the two middles line up at the root in the chain and nowhere in the clevis, and the walk reaches cells small enough to line up only by splitting. If so, a pair moved to its nearest points before it is measured would answer each line at the root.

Neighbours: `a-lower-bound-that-fails-all-over-a-leaf-refuses-by-budget-unless-the-leaf-is-a-point` is the same over a box of sizes; here there is no box. `a-wall-exactly-at-its-required-clearance-refuses-by-budget` was the tie.

**Done when** the pin that is too fat, and the claim a little past the gap, are Violated at the drawn sizes, and `the_pin_has_the_gap_for_play_and_a_claim_far_past_it_is_violated` (`demos/tour/tests/clevis.rs`) asks just past the gap.
