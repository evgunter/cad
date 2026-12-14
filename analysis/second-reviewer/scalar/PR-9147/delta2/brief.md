# Re-read brief: PR 9147's delta pass, rulings 1, 2, 3 and 5 (SCALAR)

You reviewed this PR's frozen head `ad27299cd`. The lane has now built the orchestrator's fix list, `briefs/fix-the-composite-states-its-enclosure-delta.md` on `scalar/briefs` at `d4897d8d564`. Re-read the new head against **rulings 1, 2, 3 and 5 only**.

- **Frozen head:** `900679ed43a4d7164aee097626c4f8ceba0fb72f` on `scalar/the-composite-states-its-enclosure` (PR 9147). Review that head only; do not review later commits.
- **The lane's account:** the PR body's "Delta pass" section and its report comment. Treat both as claims to check, not findings.
- **Bar:** the same as before, `briefs/reviewer-common.md` and `docs/prompts/reviewer-style-lane.md`. Keep to the four rulings, plus any defect the pass introduced while fixing them.

## What to falsify

1. **Ruling 1, the near end.** A shallow crossing near an end that reads ON is now a joined meeting with its band bracket. The face reading places it as `Pierce … In` where the whole bracket decides the trim side, and refuses typed, naming the crossing, where it does not (`Place::decide_bracket`, `RunRead::at_every`).
   - Find an offset, pose or ε where the pierce is still dropped silently (`NoInterior`), or placed on a side the bracket does not decide.
   - The lane says one review's offset row reads `Pierce In` at y = 0 and a typed run-across-the-trim refusal at y ≥ 1. Is that refusal right, or does it refuse a pierce the bracket does decide?
   - Do the offset twins and the steep/shallow pair that replaced F1's row 1 pin it?
2. **Ruling 2, the knot.** A transversal crossing at a knot is placed whatever its pose. Wherever a two-piece arm errs, its window holds the whole run it read, both pieces.
   - Find a `?` or error arm whose window is still one piece's bounds, or a knot crossing that is lost.
   - Check the PR body's list of every `?` and its disposition against the code.
   - Check the forced-error row shows the window holds the root.
3. **Ruling 3, past the box.** Where `L` passes the box, the composite refuses typed at `f64`. `L` is now read per coordinate.
   - Find a crossing past the box that is still admitted, or a band bracket that misses its root and is admitted.
   - **Weigh this, the lane's own finding:** a part about 600 m out with its chart origin beside it now refuses, because `L` sums `|Pᵢ| + |Oᵢ|` per coordinate, about 1220 against the box. Is that refusal right? It may overstate the rounding the numbers actually carry (both terms are ~600 m in magnitude), and so refuse parts that stand inside the box. Or it may be the honest stand-in for `R` until `Tol` threads. Say which, with a measurement if you can make one cheaply. Say what `L` should be if the refusal is wrong.
4. **Ruling 5, unpinned guarantees.**
   - The origin-term and zero-reach rows should go red under their mutants. Re-run both mutants.
   - The door proving a band bracket's ends instead of deciding them is argued in the body as an equivalent mutant at `f64`. Is the argument right, and is there a scalar where a row can tell the two apart?

## Report

Report as before:
- the verdict on the ladder;
- findings MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION;
- the four rulings, each held or falsified;
- style;
- executed and not executed;
- deviations.

Push useful rows on your own review branch, with no Co-Authored-By trailers. Send the report to the orchestrator by `send_message` to `@parent`, as its text, not as a file path. Do not post on GitHub.
