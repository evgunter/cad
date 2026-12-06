# Trace, then fix: a square run is signed as built but refuses turned, moved or mirrored (P2, trace-first)

Row: `work/embedchart/a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored.md` (on main). Read all of it, including the two traced sites from review B of PR 8450.
Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
Branch: `embedchart/square-run-poses`.
Measure harness: `embedchart/square-run-t-measure` (TMP_GATE door, the fat-bar and tie-bar asks); review B's REVB_CE pose probe is on `embedchart/square-run-t-review-B`.

## Background (PR 8450, merged)

graph_of reads a run over a t square to both leaving directions, retrying with the carrier's t. As built, the fat bar is 191/74.

Turned and mirrored withdraw 360 stops each at corner_extreme's exact-zero `along` test (step ≈ ±4e-16).
- Correlated, not causally traced.
- Exact zero is a rigorous [0,0] enclosure, so as-built is sound. The other poses are a completeness gap.

The 100-out pose withdraws 449 at short_of: O's end reads 1.1e-14 past vc toward the strip.
- That is the strip-side miss, which stays REFUSED by ruling: bridging it needs the joint (vertex) concession.
- Do not bridge it. Confirm it is the cause, and leave it pinned as a refusal.

## Step 1: trace, causally

For turned and mirrored, take one refusing ask each and trace from the refusal back to the withdrawal.
- Is the exact-zero `along` test the cause?
- What does the face's geometry need there? An enclosure of `along` that straddles zero while the true value is zero: does a sound reading exist that does not need exactness? For example, deciding the side from the corner's structure (which edge the zero runs along), not from the sign of a computed step.

Report the trace and the candidate fixes before implementing if they differ in soundness argument or reach. Otherwise proceed.

## Step 2: fix

- Sound, with no concession (no new ε, and not on_vertex's).
- Pin the poses as rows, with the 100-out pose pinned as a refusal.
- Add a unit row for the mechanism.
- Measure the fat bar and tie bar in all five poses before and after, and post the per-ask diffs.

`injective.rs` is shared.

Open a PR, but do not merge it. Report via send_message to "@parent".
