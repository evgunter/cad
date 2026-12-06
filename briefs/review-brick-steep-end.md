# EMBEDCORNER: review of the brick P0 fix (PR 8433; dual FULL review; you are one of two)

Branch `embedcorner/brick-steep-end`. **Your dispatch names the frozen head.** Its base is main.

- **The red.** `sweep::all band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`
  refuses at `Uncertified { a: FaceKey(10v1), b: FaceKey(12v1), shared: Vertex(18v1), arm: Departure }`.
  It was traced to PR 8309 (`embedchart/grid-on-line`). That PR's `clearance::cut_at` (via
  `injective::corner_cut`) puts a cell side on face 10's line edge 24v1 at a non-dyadic v. Every
  cell below the line then reaches `Q` no further than `V`'s line. `quadrant` builds `R` as the
  cell's hull widened to hold `V`, so `R ∩ Q` has no width (`y.1 == 0`), and the presentation
  refuses `Local`.
- **The ruling** (orchestrator, 2026-12-06): the fix is ours, option (A). (A) presents a
  non-degenerate `R` that contains the face's part. Where the cell reaches `Q` no further than
  `V`'s line, `R` mirrors the cell's reach across that line. The soundness argument goes at the
  site, covers both legs and both leans, and takes `h` from the cell. Option (B) is declined and
  logged in the row. Review whether the code implements (A) soundly.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full. It is the second half of this review, and its
  output section is owed.
- `briefs/brick-steep-end.md` on `origin/embedcorner/briefs`: the implementer brief. Treat it as
  a hypothesis about the tree.
- The PR body, and the unit's row
  `work/embedcorner/main-red-the-brick-through-a-steep-elliptic-end-refuses-at-a-vertex-at-f64.md`:
  the bisect, the trace, the fix, the measurements, the sweep and the declined (B).
- The diff: `git diff $(git merge-base origin/main <head>)...<head>`. The code is
  `injective.rs`: `past_line`, its use in `quadrant`, `quadrant`'s doc, and two rows in
  `mod presentation_rows`.
- `present_quadrant`, `quadrant` and `beside_line` in full, and `sign_on`'s `Zero::Point` arm.

**Why dual FULL.** `past_line` changes the region a corner certificate signs over, on every cell
whose hull touches a line. If its premise is wrong, the certificate signs a region that does not
hold the face's part, and a crossing certifies.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants). Mark
each HOLDS, FALSIFIED or UNSURE, with evidence and a confidence.

1. **The premise: "the face's part of such a cell is on the line, `Q`'s side along the other
   axis".** It is taken from `present_quadrant`'s argument "for any rectangle holding the cell
   and `V` that its reads pass".
   - Is `present_quadrant`'s argument really stated for any such rectangle, or only for the hull?
     Quote it.
   - Does every read `quadrant` makes use the mirrored `R`, not the cell or the old hull? List
     each read: walls, the vertex test, the periodic-turn check, and the leg reads.
   - Build a cell with `hi == 0` on an axis where the face has a part *off* the line inside the
     cell, for example where the cell's side lies on the line but the face also continues past
     `V` on that side. Does `quadrant` still present it, and is that sound?
2. **The superset step.** "A separator signed over `R ∩ Q` is signed over the face's part."
   - This holds only if the face's part lies in `R ∩ Q`. Check it at both legs and both leans,
     with `x.1 == 0` and with `y.1 == 0`.
   - Can the mirrored `R` reach a second vertex, another wall, or more than a periodic turn that
     the hull did not? The doc says nothing in reach bounds the face but `walls`. Does that still
     hold of the mirrored `R`? Build the case: a cell near the line whose mirrored reach crosses
     another edge of the face.
3. **The degenerate inputs.**
   - The cell is a point or a segment on the line (`lo == 0` and `hi == 0`). `past_line` returns
     `(0, 0)`. Is that reachable, and what happens?
   - `hi` slightly positive by a rounding (the lane measured 5.2e-16 at the node-sector cell). The
     lane built a "touch" for it and then removed it, saying the thin `R` already certifies at
     pair level because `sign_on` levers `Zero::Point` at its arm. Check that claim and its row
     `a_quadrant_of_no_width_departs_at_its_arm`.
   - `hi` is `-0.0`.
4. **`h` and the extent.** `h = −lo`, so `R` at most doubles. On a periodic axis, can the doubled
   `R` exceed the turn bound that `quadrant` checks? Is the check made after the mirror?
5. **Rows and mutants.**
   - Re-run `a_line_corner_is_its_quadrant_from_a_cell_past_either_axis` (8 presentations) and
     `two_cylinder_corners_certify_from_a_cell_whose_side_is_the_ruling`. Apply the mutant (the
     hull kept) yourself, and confirm both rows red.
   - The lane says that both leans are covered, because `present_quadrant` returns the last rung's
     refusal, so `Local` means both refused. Check it.
   - Add a mutant that mirrors on the wrong side (`(−hi, hi)` or `(lo, lo)`). Does a row red?
   - Do the rows assert the presented `R`'s extent, or only that it is wider than 0.01? Would a
     wrong but wide `R` pass them?
6. **The sweep.** The lane says only `quadrant` shares the gap. Line clips and
   `present_line_corner` present a zero-width `Zero::Side` levered at its arm; `beside_line`
   already widens; `sign_on` levers at the arm.
   - Check each.
   - Grep for every other construction of a hull widened to hold a vertex, and for every reading
     that refuses on a zero width.
   - The lane's third census arm (main with the cut switched off) found 8 refusals at a shared
     Edge, traced to `graph` reading no graph at a two-line chart corner whose line sits 7e-15
     inside the cell. It filed these on EMBEDCHART's open P0 instead of fixing them. Is that
     trace right, and is it truly not `quadrant`'s path?
7. **Nothing certifies that should not.**
   - The census door is byte-identical against main f6f1dd25ae across all 3159 asks. Re-tally
     it yourself from the lane's files, or re-run a subset.
   - The brick's file and the three cited rows' tests pass (48). Re-run the brick's file.
   - Run topo's `presentation_rows` and `margin_rows`, and mesh's `winding_rows`.
8. **The cross-program edit.** The PR adds a "More witnesses" section to EMBEDCHART's P0 row
   `a-corner-cut-along-an-edge-to-a-convex-corner-leaves-a-half-no-depth-presents`. Is it
   accurate, and does it change anything but evidence?
9. **The texts.** `past_line`'s and `quadrant`'s docs and the unit's row must say what the code
   does. Is the argument stated once, at the site, and findable by a stranger?
10. **CI.** The PR is draft. If no hosted gate run exists on your head, run the kernel gate
    locally (`scripts/run-gates.sh`) and report it. Main's known reds are not the PR's.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-brick-steep-end-<a|b>`, as your dispatch names it. Never merge
  that branch.
- Use the dev profile, and a private `CARGO_TARGET_DIR` and scratch directory outside the
  worktree. The session scratchpad is shared.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or
  tests, and never end your turn while one is unfinished. Run any job over 600 s
  `setsid`-detached, then poll it in the foreground.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no
  Co-Authored-By trailer. No other email or personal identifier goes anywhere. Do not name your
  model.
- Messages between sessions have been lost this sitting. Commit and push your report before you
  send it.

**Report**, in at most 120 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/brick-steep-end.md` on your branch, push, and send the orchestrator the
commit via send_message to `@parent`. End your turn there.
