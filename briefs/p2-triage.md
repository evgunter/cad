# Brief: re-measure EMBEDCHART's open P2 rows on current main (triage)

The presented-partners row (2026-11-22) turned out to have all 8 of its tests passing on main once this week's corner work landed (PRs 9408–9472; closed in PR 9540). Other open P2 rows in work/embedchart/ may be stale in the same way.

Branch: embedchart/p2-triage, from origin/main. Measurement goes on embedchart/p2-triage-measure (never merges). Open one PR titled "embedchart: re-measure the open P2 rows on main <sha>". It contains row edits only, plus one log line.

## Scope
Every work/embedchart/*.md with priority P2 and status open. Skip:
- the parked seam row;
- the-graphs-side-readings-across-a-runs-junction-read-psi-continuous (filed this week).

## For each row
1. Find its witness or reproducer: a named test, a fuzz seed, or a probe. If it has none (a code-shape or style finding with no failing case), mark it "shape only, not re-measured" and move on.
2. Run the witness on current main. Where the row's claim is a door verdict, use the census door from embedchart/run-junction-measure-final a9195069a8 (clearance.rs/validate.rs, measure only).
3. Classify the row:
   - FIXED: the witness now passes or certifies. Close the row with a short "Closed" section: what you ran, the result, and that what moved it was not bisected.
   - STILL: it reproduces as described. Append a "Re-measured <date> on <sha>" line with the numbers.
   - CHANGED: it reproduces differently. Append what changed; don't re-scope beyond that.
4. Edit no code, and no other program's work/ dir. If a row's witness lives in another program's file, run it anyway (running is not editing).

## Report to @parent
A table of every row with its class, the witness, and the numbers before and after. List the slowest witnesses you skipped, and say why. Include gate ok on the PR head. Keep the PR small and factual.
