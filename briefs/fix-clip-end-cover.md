# EMBEDCHART — fix pass: clip-end-cover (PR 8046)

You are the **fix-pass implementer** for PR evgunter/cad 8046, branch
`embedchart/clip-end-cover`, reviewed at head `5cf086b214`. Both
reviewers returned **APPROVE-WITH-FIXES**, with no unsound finding.
Read `briefs/trace-then-fix-common.md` (same branch) for mechanics,
local-run limits (dev profile at opt-level 1; release OOMs) and the PR
conventions. Read the PR body and diff. Work on the unit's branch:
merge `origin/main` first, with a merge commit, never a rebase.

The reviewers' probe rows are on their branches; take what you need:
- `origin/embedchart/clip-end-cover-review-A` (`6fef0ba21`, rows
  `rv_a_*`);
- `origin/embedchart/clip-end-cover-review-B` (`896b6e74e`, rows
  `review_b_*`, mutant switches `TMP_M2`..`TMP_M9` in
  `present_chart_in`).

**Never land the `TMP_` switches.**

## Fixes (all required)

1. **Pin the joint run-through in reach.** Mutant M5 replaces `&same`
   with `&[ei]` in `present_chart_in`'s `line_ranges(b, lines, &same,
   held, Some(ei))` call. It passes every row, and it errs toward
   certifying too much: it reads a cell inside a joint's bridged range
   as `Vacuous`. Land a row that is red under M5 (review A's
   `rv_a_cell_in_a_joints_bridged_range_is_reached_by_the_line` is
   one), and run M5 to show it.
2. **Kill the surviving mutants.** Each needs a row that goes red:
   - M6: `is_none_or` changed to `is_some_and`, so a line whose ranges
     do not certify is dropped. This is the over-certifying direction.
   - M8: the `meets` concession widened to 1e-9 relative.
   - M7: the ±1-turn ladder removed, keeping only the nearest wrap.

   If one cannot be killed, argue why in the PR body. Run each mutant
   and report it red.
3. **Tighten the body row's pinned refusal.**
   `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`'s
   `Interval` pin checks only `Departure` + `SharedCell::Edge(_)`.
   Make it check the pair its doc names: wall `1v11` × plane `12v1`,
   at the wall's cell past its arc's end, or whatever identifies it
   stably. Then it cannot pass while refusing elsewhere (review B's
   M9 made it refuse at `1v11` × `7v7` unseen).
4. **Fix the stale docs in `injective.rs`:**
   - `present_chart`'s doc (~:2590), "A line the cell lies on the face
     side of bounds it there": now only where its edges reach the
     cell.
   - `vacuous`'s title (~:2175), "a cell every near line puts on its
     non-face side": no longer true.
   - ~:2606, "No line's reading depends on another's": a line's reach
     reads the same-side lines' joints. Order-independence still
     holds; say that instead.
5. **Name the concession honestly.** `meets` takes the span
   `few_ulps` in, which makes "does not reach" easier, a concession
   granted in the opposite sense to `covered`'s. List it in the module
   header's concessions as what it is, and update the count. If a gate
   or row pins the count, update that pin in the same commit. Do not
   keep the number at six by nesting.
6. **The filed issue**
   `a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it`:
   add the mechanism both reviewers traced. `few_ulps` is taken at the
   cell's end after a whole-turn shift, so a range stored near 2π gets
   1.8e-15 of slack at a cell near 0, against 1.1e-14 at its own
   scale. The true end is 2π, and only the enclosure reaches. Review
   B's M9 (slack at the range's own scale) clears that pair. Do not fix
   it here unless it is a one-line, sound change you can show with its
   own row; otherwise sharpen the issue.
7. **Style:**
   - `meets` evaluates `into(r)` twice and restates `turns(0)`;
     simplify it.
   - `present_chart_in` calls `Lines::of(piece.surface)` again after
     binding `lines`.
   - The same-side filter is built in `present_chart_in` and again in
     `vacuous` (`same_side`); share one helper.
   - `meets` and `covered` are the same shrink-and-wrap reader written
     two ways, and `covered` moves by bare `±TURN`, bypassing the
     `turns(k)` door. Unify them through the door if that is
     behaviour-preserving, and show it with the injective rows and the
     census door on the PR's witnesses. If it is not, file a row and
     leave it.

## Done when

- Every fix is pushed, CI is run, and the PR body is updated in place:
  the mutants table gains M5–M8, plus a short "Review fixes" section.
- `python3 scripts/work.py lint` passes.
- Your final message lists each fix with its commit and evidence. It
  does not name your model, and commits carry no Co-Authored-By
  trailer.

Do not merge.
