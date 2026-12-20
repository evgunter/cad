# Review brief: PR 9676 (a curved pair parting beside a shared arc certifies on the strip)

Read review-common.md first. PR: https://github.com/evgunter/cad/pull/9676. Review the head named in your prompt. Read the PR's body and comments, the implementer's brief briefs/land-curved-strip.md (on this briefs branch), and the rows the PR touches under work/embedchart/. Read DESIGN.md :1028-1064 ([topology.census] injectivity).

## What changed (per the brief; confirm against the diff)
- `Piece` gains `toward: Option<usize>`, a shared edge the piece is presented toward. `Piece::walls()` returns local.edges ∪ toward, and chart_walls, the plane's walls and present_chart's line loop read it.
- In `strip` (injective.rs), for each shared edge that is not a line, both routed pieces are presented toward it with Near = {(i,j)}, certify_pair_in is called, and only Certified is kept. strip_rect (the line half) is unchanged.
- clearance.rs +213: find out what this is (tests? a probe?). Check that it is in scope. The user ruled that EMBEDCHART lands clearance.rs fixes, but a probe left in the source is not a fix.
- Two new rows were filed: a mid-lens P2 and a "strip's plane hull" row.

## What to check
1. **Soundness.** A pair can certify only if it is truly parted. Can presenting toward an edge the cell does not hold, or a grown R, ever answer Embedded for a pair that crosses? Check the crossing negative (two cylinders x²+y²=1 and x²+z²=1 sharing the arc y=z) and every true-crossing row. Try to build one more crossing case beside a shared arc.
2. **Only Certified is kept.** A Split or Refuse from the strip falls through to the old path unchanged, so the strip only ever adds Certified. Is any result discarded that should have been kept?
3. **Mutants.** Re-run at least "skip the toward read" and "sign sep 1 over the cell instead of R". Check that each is red, and look for a survivor in Piece::walls().
4. **Measurements.** The door ask-by-ask, the fat bar and the tour walk: does anything regress, slow down or change verdict? Is each claim in the PR body backed by output?
5. **Rows.** Is EMBED's/EMBEDCHART's curved-strip row closed or re-scoped honestly? Are the two new rows real, with file:line, and correctly prioritised? Any edits to another program's work/ dir?
6. **Rules.** No trailer; no identifiers; census pins honest; slow-set additions (.config/nextest.toml) have timing comments; docs match the code.

Report your findings to @parent, each with file:line and severity (blocker / should-fix / nit). Don't push to the PR branch, and don't comment on GitHub.
