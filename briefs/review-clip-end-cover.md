# EMBEDCHART — review: clip-end-cover

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8046, branch `embedchart/clip-end-cover`.
- **Frozen head**: `5cf086b214256cff6c132ed85b01a1bca9f17fa0`.
- **Implementer brief**: `briefs/clip-end-cover.md` and
  `briefs/trace-then-fix-common.md`.
- **Rows**: `work/embedchart/zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair.md`
  (carrier) and `work/embedchart/vacuous-reads-a-cell-at-a-corner-local-at-every-depth.md`.
- **Probe branch**: `embedchart/clip-end-cover-review-<your letter>`.

## Claims to falsify

1. **Reach is sound as a clip.** In `present_chart_in`, a near iso line
   whose edges (run through their joints) meet the cell's span along
   the line only at an end, or not at all, is dropped as a clip. The
   claim is that this only enlarges the presented rectangle and can
   never let a face be presented where it is not. Try a cell that an
   edge enters by less than `few_ulps`, and a cell where the run-on
   through a joint turns the line away.
2. **Reach is sound as "inside".** Such a line no longer stops
   `vacuous` from being asked. The claim is that `vacuous`'s premise
   then holds: no edge enters the cell's interior, so the cell is
   wholly in or wholly out. Build the fixture that would make
   `vacuous` read a cell that holds part of the face as empty. M2 in
   the PR body is one such fixture; find another, especially one at a
   periodic seam or across a whole-turn shift in `meets`.
3. **`meets` reads ranges outward.** It reads each edge range as an
   enclosure moved by whole turns, with the span's ends taken
   `few_ulps` in, as `covered` does. The claim is that this adds no
   new ε concession: the module's count stays at six. Check the
   concession list and whether "in" is the sound direction for
   *reach*, given that dropping a line is the generous act.
4. **Mutants M1 and M2 go red on their rows.** Run them.
5. **No pinned refusal turns to `Embedded`; no ask reads `Crosses`.**
   Use the census door on bodies the PR did not ask. Suggestions:
   - the `germ_*` families outside the PR's list;
   - `contact11_*`;
   - the tour scenes;
   - the fillet group at `Interval`.

   Look especially at asks that move to `Embedded` by way of
   `Vacuous`.
6. **The new body row.** It covers the collar with the wedge, in every
   pose at `f64` and `Interval`. Check that the one pinned-refusing
   `Interval` pose is honest: that its edge really does reach the
   cell, by a rounding.
7. **The §5 sweep is complete.** Check that no other reader gives an
   iso line a role in a cell from its value and face side alone,
   without its edges' reach.

## Out of scope

- The reflex-corner question (keep `Local`, or present the cell and
  zero the vertex) is left open by design.
- The red rustdoc gate on main (`geom-brep` intra-doc links).
- The runner-dependent `ruled_region_rows` census is GREEN's.

Neither is a finding against this PR.
