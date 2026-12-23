# Design fork: what a reached cap is, and how the kernel says it

SCALAR, row `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md` (P1, H, design).
Protocol `e4f7f90fbdb` (`docs/DESIGN-FORK-PROTOCOL.md`). Brief: `briefs/designer-a-reached-cap.md` on `scalar/briefs`.

## Draw (2026-12-23T09:06:22Z)

- Byte 1: **152**, at least 86, so **two designers**.
- Byte 2: **245**, odd, so **Fable is A and Opus is B**.
- Each designer is a cloud session of its own, read-only: A `session_013mPGJ4rwV5h4dyt4xdghyh`, B `session_013mPGJ2wvopqBXPawZRLY6X`. Both created 2026-12-23 09:07Z.
- B reported 2026-12-23 09:12Z: `scalar-a-reached-cap/round-1/B.md`.
- A reported 2026-12-23 09:17Z: `scalar-a-reached-cap/round-1/A.md`.

## First reports (recorded before any reconciliation)

| | answer | one line | confidence | rejected the framing | ratified text |
|---|---|---|---|---|---|
| A | A refinement stops short in two ways: at its *floor* (it stopped paying: a kernel limit) or at its *wall* (the work allowed ran out while it still paid). Only the wall is a cap reached: a standing of its own, whose recourse is the work allowed, by one work scale for the run. | The missing concept is the stop, apart from the reading that it stopped on. | likely; the split, sure | yes: the row's sketch would move stalls onto the new class | `[failure]`, `[failure.taxonomy]`, `[tolerance.recourse]`, `[tolerance.measure]`, geom-core README |
| B | A cap is a number that, made larger, could only turn a refusal into an answer. Reaching one is a fourth kind of failure, made by a spent work counter and by nothing else, with one standing and the recourse to raise the limit, by one factor for the run. | The test is what a larger number would have changed: floors, stalls, settings and admission limits are not caps. | the class, the test and the one standing, sure; the one factor, likely; the ladder rank, unsure | yes: "several things under one word" | the same, with `[loud-failure]`, and geom-brep README C2 once the image is fixed |

**Agreement in the first reports:** on the cut (work ran out, against refinement that stopped paying), on the invariant (raising the work allowed never exchanges one answer for another), on one standing and one minting counter, on raising the limit as the recourse, on one run-wide factor, and on the floor that every refinement owes. **Split:** whether a loop with no floor yet may claim the new standing; where the factor is stated (beside ε, or an argument of the call) and whether the document records it; the ladder rank; the words.

## Round 2 (sent 2026-12-23 09:18Z, `briefs/fork-reached-cap/round-2.md`)

- A reported 09:21Z: `scalar-a-reached-cap/round-2/A.md`. Moved to B on the token (any spent counter mints it), on three stops and not two, on the factor as an argument of the call, on the document (left out), and on the taxonomy row. Holds that a loop with no floor stands as a kernel limit, with the token as its payload. New: a value that a cap cut short is decided on and never built with.
- B reported 09:22Z: `scalar-a-reached-cap/round-2/B.md`. Moved to A on the loop with no floor and on a reached value that is already definite. Moved by the code from an argument to a scope for the factor. New: four sites where a spent bound picks the answer today, and the rule that such a bound is a setting.

**After round 2.** Agreed: three stops, the standing and its rank, what was reached, the document, the floorless loop, the invariant and its test. Split: argument or scope for the factor (A argument, B scope); whether limb 2's bound is a cap or a setting, and so the first unit; whether a floorless loop's refusal carries the token.

## Round 3 (sent 2026-12-23 09:24Z, `briefs/fork-reached-cap/round-3.md`)

- Exposure: the orchestrator put four facts checked on main into the brief, the same text to both. The first, that an ambient ε was tried and reversed, bears against B's scope.
- A reported 09:25Z: `scalar-a-reached-cap/round-3/A.md`. Moved to B on limb 2's bound (a setting), on the first unit (the offset fit alone) and on the door that a floorless loop cannot reach. Holds the argument for the factor.
- B reported 09:28Z: `scalar-a-reached-cap/round-3/B.md`. Moved to A on the argument, withdrawing the scope, and part-way on the token. New: limb 3's cover is a fifth site where a spent bound picks the answer.

**After round 3: agreed.** The factor is an argument. Limb 2's and limb 3's bounds are settings, and the first unit is the offset fit alone. Any spent counter leaves its token in the refusal, and only a loop with a floor or a stall rule can make the standing. For the constructions each wrote one sentence, and the two say the same: whether a cap was spent never picks an answer, and a bound that does is a setting. No split is left. The orchestrator takes the words from both.

**`[ev]` PR 10010**, opened 2026-12-23 09:32Z; the row's first commit rides it. The designers stay idle until Ev answers.
