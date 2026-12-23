# PR 10086: the adjudication (orchestrator, 2026-12-23 13:58Z)

Verdict given: APPROVE-WITH-FIXES. 0 MAJOR, 5 MINOR, 2 NOTE. Eleven claims: 7 held, 4 falsified in whole or part (2, 4, 6, 10).

| # | Raised as | Ruling | Why |
|---|---|---|---|
| 1. limb 2's cone verdicts and bounds moved, undisclosed | MINOR, DEMONSTRATED | ACCEPTED, MINOR | 66 of 1,416 poses go from refused to certified, none back, none false. The body and the row say that no part moved |
| 2. `limb_sup` is held by one row | MINOR, DEMONSTRATED | ACCEPTED, MINOR | 411 of 412 green with it forced to 0 |
| 3. `EdgeErrors::of`'s read of `limb_sup` is unpinned | MINOR, DEMONSTRATED for what ran | ACCEPTED, MINOR | The one production reader; its loss would be silent |
| 4. tracker rows disagree | MINOR, BY-INSPECTION | ACCEPTED, MINOR | |
| 5. `round_bound`'s refusals are unpinned | MINOR, DEMONSTRATED green, reach unsure | ACCEPTED, MINOR | A silent zero is the failure |
| 6. a Face reading across the apex undercuts its nappe | NOTE, DEMONSTRATED, main's own | ACCEPTED, NOTE: filed already, P2 | |
| 7. "must not undercut" is unpinned | NOTE, DEMONSTRATED | ACCEPTED, NOTE | |

Style: absent values that pass, accepted with 2. `limb_sup`'s two kinds of number: accepted in its doc, since limb 1's number is a limb's and rides at `f64` with the other. `over_at` partial: the implementer's, by row 0 of the failure taxonomy. Near-duplicate rows: accepted.

The dispatcher's brief had claims 2, 4, 6 and 10 at least partly wrong.

Served version: `claude-opus-5-6` (`get_session` `last_served_model`). Dispatched 12:51Z, reported 13:53Z (62 minutes). Tokens: 75,747 out, 15,601,207 cache read, 419,188 cache write; $7.99.
