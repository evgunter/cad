## Reconciliation reply (designer B), after reading A's report

**Do I keep the structural route over A's?** Partly. I now put A's distance-first change first and the structural route second, as the destination rather than the alternative.

- A's point about PR 9319 is right: the fallback reads `Side` regions directly, so the boundary pass must be distance-first whatever the join does. I concede that.
- I still want the structural route ruled as where the edge's certificate ends up. A's own residual is the reason: under distance-first alone, a rim within ε of the plane on a shallow wall can only refuse typed. It never builds.

**Does the structural route handle the shallow-wall residual (cover > ε, rim within ε)?** Only after a correction to my own report, and none of this is measured.

- My third reading ("every exact solution beside the rim within ε") is the cover, so as written it fails at 1.4ε exactly as A's does.
- The repaired reading is "no exact branch reads apart from the row".
- On the far side, the clear test proves there is no branch, so the rim builds. The clear test survives there as a proof of emptiness.
- On the near side, a real curve lies about 1.4ε in, the two do not read apart, and it escalates typed. That is a real ambiguity, and it is the same pose A flags as a possible second desync.

**A branch leaving the rim partway.** This is not specific to the structural route.

- If the rim stays within ε along its whole length, the row is the curve and no node is needed.
- If a branch really departs inward past ε, both routes need a node there. Under distance-first the cover fails and the side falls to its roots.
- I have no design for that node. I would refuse it typed and file it.

**Measured facts in A's report I dispute.** None.

- Our runs are complementary: A's are at SSI level, mine at body level. Mine cover A's "not measured" pair: the brick 1e-13 and 0.9ε below the rim, and the brick turned 3e-13 rad, all build closed under the sign-blind switch at the closed-form volume (same error as the exact-flush build). 1e-16 below also builds.
- One provenance detail I could not confirm: I found "sounds good!" and "this is good!" in the PR 3862 / 4012 threads, but not the "cool" A quotes.

**Net position for the Ev PR.** Agreed core: within ε decide by distance, never by sign; strike C2's "no piece of it clear" / "and not clear"; limit C3's clear clause to sides not decided within ε; reject typing-only. Add A's second piece (a typed in-band refusal instead of `JoinDesync` for a site near an in-band side with no region). Put to Ev as the one remaining lean: whether a rim known in advance should end up certified structurally per PR 5933 (which would let the far-side shallow-wall pose build) or stay a witness edge under the side arm.

My first handback (full report with For Ev / For the orchestrator) stands as delivered, with the one correction above to its option A's third reading. No new builds were run for this round.