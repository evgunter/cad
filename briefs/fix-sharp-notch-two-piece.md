# Trace then fix: a torus run's sharp notch at its vertex needs a two-piece presentation (P2)

Row: `work/embedchart/a-sharp-notch-at-a-runs-vertex-needs-a-two-piece-presentation.md`. Read it whole.
Discipline: `briefs/trace-then-fix-common.md` here and `docs/prompts/implementer-discipline.md` on main.
Branch: `embedchart/sharp-notch-two-piece` off current main.

## Context since the row was filed

- PR 8450 landed the square run (square_to_both graph at a run).
- PR 8575 changed `places_line` and `gradient_norm`.
- PR 8636, if merged by the time you read this, offers both graphs at a run (`graphs_of`, `.any`); otherwise it is in review. Its reviewer found that on the barrel rows the carrier graph alone parts everything the square graph does.
- EMBED is building a torus carrier in `implicit_of` (`embed/torus-carrier`). Designer A's probe (`PROBE_TORUS` on `embedchart/design-interval-reflex-A` @ 9df12d3c0) turned the fat ring's "bar less the ring" as built.

## Step 1 — measure first (report before building)

1. Re-measure the fat corner bar on current main (with 8636 if merged): how many of the row's 12 `graph_run` asks still end there?
2. Do the same with `PROBE_TORUS` cherry-picked, as evidence only. Does the torus carrier read any of the 12?
3. For whichever asks remain, confirm the row's shape at the cell: the other edge advancing ~0.02 at V, undecided over its piece.
4. Give the two-piece presentation's soundness argument before you build it:
   - the cell's part is exactly piece 1 ∪ piece 2;
   - piece 1's past-curve reading;
   - piece 2's cone reading at V;
   - the refusal where the continuation leaves R or meets the other face.
   Does it need any concession? If yes, stop.

Report via send_message to "@parent" with the numbers and the argument. If the re-measure shows nothing left, say so; the row then closes or re-scopes.

## Step 2 — after the go

- The presentation, wired into `pieces()`.
- Unit rows, plus a mutant per argument step, each red.
- Before/after: the fat bar census, the posed census, the tour walk.
- Open a PR. Do not merge.

`injective.rs` is shared: name your territory in the PR body, and check `work.py territory`.
