# EMBEDCORNER: review of PR 8128, wall-strict (single FULL review)

- **PR:** 8128, branch `embedcorner/wall-strict`, **frozen head `bc112ee3c6`**, base main
  (merge-base `765a1e2da0`).
- **Unit:** `work/embedcorner/a-wall-crossing-a-line-at-a-cell-side-the-line-bounds-is-read-by-wall-within.md`.
  The row closes on the branch.
- **The finding it fixes:** MAJOR-1 of `review/short-other-edge-delta.md` on
  `origin/embedcorner/review-short-other-edge-delta`.

**Read:**
- the PR body (the record);
- the diff, `git diff 765a1e2da0...bc112ee3c6`;
- the measurements on `origin/embedcorner/wall-strict-measure` (`measure/wall-strict.md`);
- `docs/prompts/reviewer-style-lane.md` in full. Its output section is owed.

**What the PR claims.** Three readings, and one new function, `wall_past`, built on `wall_told`:
- `present_line_corner` asks every point of a wall in hull(R, cell) to lie strictly on the
  face side, wherever the cell stops.
- `present_plane_corner`'s `above` now reads through `wall_past`.
- `beside_line` asks its zero side strictly with `wall_past`. It keeps `wall_within`'s relaxed
  rule at the cell's own sides, where the only claim is "cell \ R holds no boundary".

**Falsify** each claim below, by execution where you can, and mark it HOLDS, FALSIFIED or UNSURE with evidence.

1. **The line corner is now strict wherever the cell stops.**
   - A wall on the line, across its continuation, tangent to it, or touching at the vertex:
     each is refused, in a cell that stops at the line, crosses it, or stops short of it.
   - Check both scalars. At Interval, a straddle at the line must refuse.
   - Check copies a turn away on a periodic chart.
2. **`wall_past` computes what the plane corner's old `above` did.** The plane corner reads
   exactly as before. Run a one-ulp mutant at `y = 0` on the plane path and see what reds.
   The PR says no plane row has a wall one ulp above `y = 0` (M3); build that row's case.
3. **`beside_line`'s split is sound.**
   - **The zero side:** a wall on it, or crossing it, refuses wherever the cell stops.
   - **The relaxed sides:** argue or falsify that "cell \ R holds no boundary" is all the
     reading claims there, so a wall crossing a cell side is harmless. Try a wall crossing
     a cell side and then entering R.
   - M5 is said to be load-bearing (strict there refuses a valid face-side wall). Check it.
4. **Nothing else reads walls through the relaxed rule where it claims the points.**
   - Read the PR's sweep: every caller of `wall_told`, `wall_within`, `walls_read`,
     `graph_beside`, `apart` and `beside_of`.
   - Read the domain pass (a relaxation made by the domain a wall is asked over).
   - Find a reader it missed, if one exists.
5. **The mutants reproduce** (M1 to M6), and a mutant that keeps `wall_within` at the line
   corner's zero side reds.
6. **Nothing certifies that should not, and the "nothing moved" claim holds.** The tour walk
   is byte-identical, and the census door is identical (4424 E, 147 C, 36 R over 4607 solids).
   Reproduce one of these, or check the measure branch's method. A pure tightening that
   moves nothing is plausible, but confirm the walk actually reaches the changed sites:
   the PR says 58 line-corner wall sets and 6 `beside_line` sets.
7. **The filed P3 row is true and honestly prioritised**
   (`beside-line-asks-no-strictness-at-its-line-where-the-reading-has-no-zero`).
   - Its claim: no presentation claim is false where S is unshared.
   - Say whether a face's boundary meeting itself off a vertex there is caught elsewhere
     (tier 3, the census). If nothing catches it, say what priority it deserves.
8. **CI on the frozen head (run 47149891505).** Kernel must be red only on the cone-legs row,
   which `work/green/` tracks. Verify the run's head sha.

## Mechanics

- Work in your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-wall-strict`; never merge it.
- Use the dev profile for heavy crates.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any
  job over 600 s `setsid`-detached and poll it in the foreground.

**Report** in at most 100 lines:
- verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- per claim;
- findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit the report as `review/wall-strict.md` and push. Do not name your model.
