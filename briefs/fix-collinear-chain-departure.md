# Trace then fix: a chain of collinear shared line edges has no departure separator (P1, cost M)

Row: `work/embedchart/a-chain-of-collinear-shared-line-edges-has-no-departure-separator-and-its-straight-corner-presents-as-two-pieces.md`. Read it whole, and EMBEDGATE's diagnosis it cites (`git show origin/embedgate/gate:work/embedgate/the-question-refuses-faces-meeting-at-a-cut-or-span-piece-of-a-flush-line.md`). Discipline: `briefs/trace-then-fix-common.md`.

This blocks EMBEDGATE's gate landing. The witnesses exist only on `embedgate/gate`.

## Step 1: trace, then report and wait for a go
1. Make a measure branch, `embedchart/collinear-chain-measure`, by merging `origin/embedgate/gate` over main (measurement only).
2. Re-run the two witnesses and confirm EMBEDGATE's reading from the geometry. It names three causes:
   - `planes_through`'s d×e is zero at a 180° cut, and three pieces match no arm;
   - `present_plane` presents the straight corner as two pieces;
   - `cusp` fires on a flat pair across a tie. That part is EMBEDGATE's: probe it with a TMP stamp only, to see what is left behind it.
3. Weigh the two proposed fixes:
   - **Part 1, `about` over the chain:** what does `On` listing the whole chain promise its readers (`read_apart`, the departure)?
   - **Part 2, `present_plane` straight corner as one `along` side:** this is EMBEDCORNER's code. Name every reader of a two-piece straight corner that would change. Is this a local reading, or a contract change (a design fork)? Main bodies with a straight corner exist without the gate (any face with a collinear vertex), so measure the tour and the census door on main for part 2 alone.
4. Report Step 1 via send_message to "@parent" and wait for a go.

## Step 2 (after the go)
Land the fix on a branch off main, `embedchart/collinear-chain`. Main has no witness for the flush gate case, so build unit rows that reach each new arm: a stamp hit or a reddening mutant. Include a crossing negative: two collinear-chain faces that do cross.

Re-measure on a merge with `embedgate/gate`:
- both witnesses build;
- the 15 piece-key refusals: how many build, and what remains behind `cusp`.

Run the tour before and after. Add a dated log line on `work/embedcorner/log.md` and `work/embedgate/log.md`.

PR against main; a dual Opus review follows. Don't merge.
