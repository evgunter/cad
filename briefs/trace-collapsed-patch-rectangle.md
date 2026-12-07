# Trace then fix: a whole spline patch with a placed collapsed side is presented as a plain rectangle (P1, possible false certificate)

Row: `work/embedchart/a-whole-patch-with-a-placed-collapsed-side-is-presented-as-a-plain-rectangle.md`. Read it whole.
Also read the closed row `a-pinned-corner-lofts-walls-read-as-crossing-at-distance-zero.md` (PR 8720) and EMBED's `work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`.
Discipline: `briefs/trace-then-fix-common.md`. Report Step 1 before Step 2.

## Step 1 — settle soundness (the point of this row)

The question: when a whole NURBS patch whose side is collapsed to a placed vertex V (no null edge, `Facts::singular`) is presented to `departure` as a plain rectangle, can a separator sign it apart from another face when the two really meet near V? Or does every separator stay sound on a rectangle whose image collapses a side?

1. **Reach the two-face pairs that today's walk abandons.**
   - On the f64 pinned-corner loft (main + `origin/embedgate/gate-measure`, as PR 8720's measure branch did), the walk ends at the self-pair's `CollapsedChart`, leaving 92 cell pairs unread (review A's probe on `embedchart/pinned-corner-loft-walls-review-a`).
   - Use a probe-only switch that skips or continues past the self-pair refusal, or an injective walk restricted to two-face pairs.
   - Record each two-face pair at V: its presentation, the separator offered, and the verdict.
2. **Read each separator's premise against a rectangle whose image collapses a side:** the planes through the shared cell, the carrier arm, graphs, the tie, the alone plane.
   - Which assume the chart is an immersion on the rectangle? Name any that would sign falsely: for example, a plane sign that is strict on the rectangle's interior but whose collapsed side carries a point of the partner.
3. **Try to build a witness:** a body whose collapsed side's patch really meets another face near V, and certifies. If you find one, that is the MUST. Pin it red.
4. **Answer:** sound as is (say why, and close the row as no-defect with the argument), or unsound or unknown.

## Step 2 — fix (in EMBEDCHART's ground)

- If unsound, or not provably sound: make `present_chart_in` refuse `Unpresented::Collapsed` on a whole patch whose `Boundary::collapsed` holds a vertex on one of its sides. That is the same list PR 8720 made the one list. Follow the null-edge rule.
- Pin it with a fast row that goes red without the fix, plus the witness if one exists.
- Run the mutants, the census door, the tour walk and the endpoint census (injective.rs is pinned at (335, 117)). Each new read must ask `is_certified()` or be argued in the roster note.
- Re-measure on the gate: does anything that was Embedded now refuse? List it.

Branch `embedchart/collapsed-patch-rectangle`. Open a PR with the row set to `review`. Do not merge. Report via send_message to "@parent".
