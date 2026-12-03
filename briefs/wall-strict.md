# EMBEDCORNER: wall-strict (implementer brief)

- **Branch:** `embedcorner/wall-strict`, from `origin/main` at `a7fbf066a3` or later.
- **Common terms:** `briefs/wave2-common.md` is binding. Its base clause is superseded by
  this branch point.
- **Review tier: single FULL.** It is a strictness at one decision, plus its callers. The
  claims are falsifiable by a mutant and a probe.

**Unit:** `work/embedcorner/a-wall-crossing-a-line-at-a-cell-side-the-line-bounds-is-read-by-wall-within.md`
(P1, M). Read the whole row and the review it cites:
`review/short-other-edge-delta.md` on `origin/embedcorner/review-short-other-edge-delta`,
MAJOR-1 and its probe.

**The question the row asks.** Can a wall that crosses or touches the corner's line at a
cell side the line bounds be read soundly?
- Answer it by argument first.
- If not, the coordinate-line corner (`present_line_corner`) takes the plane corner's
  strict reading: every point of the wall in `R` strictly on the face side, wherever the
  cell stops.
  - PR 8062 built that for the plane corner: `walls_read` with `wall_told`, and
    `present_plane_corner`'s `above`.
  - Reuse it. Do not spell a third wall test.
- **Trace `beside_line`'s use of `wall_within` too.** The row says its `r` can share sides
  with the cell in the same way, untraced. If it is the same defect, fix it in the same
  shape. If not, say why.
- **Decide `wall_within`'s fate.** Once no caller wants the relaxed `r0 <= c0` rule, either
  retire the rule or keep it, with the caller that needs it named at the site.

**Measure before and after.**
- The census door: harness on `origin/embedcorner/short-other-edge-measure`, ported into
  `embedcorner/wall-strict-measure`.
- The ruling's census rows.
- The tour walk (`demos/tour`, `embed_walk`).

The plane corner going strict moved nothing on the tour (V2 of the review). Say what
moves here. Every move must be `Embedded` → refusal, or nothing. A refusal moving to
`Embedded` is a defect.

**Guards to pin.** The strict test at the line, with a one-ulp mutant on each side. Pin
it in a cell that stops at the line and in one that crosses it. The review's probe becomes
an ordinary row.

**Sibling lane, live on `injective.rs` at the same time:** `embedcorner/short-shared-edge`.
It admits the read edge's own far end in the line corners and the plane corner, and is
told to use the strict reading. Whichever of you lands second merges main.

**Main's known reds** are not yours. Show each on main and carry on:
- the cone-legs row (`work/green/`);
- `recourse_roster`;
- `offer_rows::every_offered_tolerance_passes_just_below_it`;
- `square_search::the_square_wall_arm_agrees_with_the_traced_section` (fuzz-seeded,
  intermittent).
