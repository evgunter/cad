# EMBEDCORNER: review of the acute plane corner (PR 8644; dual FULL review; you are one of two)

Branch `embedcorner/acute-corner-quadrant`. **Your dispatch names the frozen head.** Its base is main.

- **The unit:** `work/embedcorner/an-acute-two-line-plane-corner-reads-its-ray-and-its-pieces-through-a-cancelling-bisector.md`
  (P0). EMBEDCHART traced it and handed it to us. At an acute two-line corner of a plane face,
  three readings cancel:
  - the spike test's ray `u1 + u2`;
  - the oblique `(e, r)` coordinates;
  - the sine along a piece axis that runs θ/2 off the zero side.

  So valid bodies refuse at the merged gate.
- **The fix** is in `pieces`:
  - a corner decided convex and acute;
  - with one shared edge, ONE quadrant piece in that edge's orthonormal frame `(e, n)`, its extents
    the cell's orthogonal projections, its zero on the edge's side;
  - elsewhere, the sector, with the ray `t1 + t2` and projection bounds.

  The soundness argument is at the site, above `let shared`.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full: the second half of this review.
- `briefs/acute-corner-quadrant.md` on `origin/embedcorner/briefs`, the implementer brief. Treat it
  as a hypothesis about the tree.
- The PR body and the unit's row.
- EMBEDCHART's trace and trial on `origin/embedchart/departure-planar-edge-measure`.
- The diff: `git diff $(git merge-base origin/main <head>)...<head>`.
- `pieces`, `ray_inside`, `cone`, `coords`, `present_plane` and the `parts` rates, in full, and
  `present_quadrant`/`quadrant`/`past_line` as the precedent.

**Why dual FULL.** This changes the region a corner certificate signs over, at every acute corner
of every plane face. If the region does not hold the face's part, or a separator signed over it
does not sign the face, a crossing certifies.

Falsify each claim, by execution where you can (constructed cells, probes, mutants). Mark each
HOLDS, FALSIFIED or UNSURE, with evidence and a confidence.

1. **The quadrant is a superset of the face's part of the cell.** At a convex acute corner with
   one shared edge, does the quadrant on `(e, n)` hold every point of the face in the cell?
   Check this:
   - for both orientations, mirrored;
   - with the shared edge either one;
   - with the cell holding the vertex, and with the cell not holding it;
   - with the cell straddling the edge's line.

   Are the extents enclosures (orthogonal projections of the whole cell)?
2. **Points off the face.** The quadrant holds points past the other edge, which are off the face.
   The argument says every separator that signs the face signs them too, since they lie in the
   face's plane on the same side of the shared edge.
   - List every separator kind that reads a presented piece (the bisector plane, `planes_through`,
     `wedges_apart`, the graph separators, `sign_on`'s arms, and any other) and check the claim for
     each.
   - Build a pair where the partner face reaches into the quadrant's off-face part but not into
     the face. Is it refused, or certified wrongly? If it is certified, does the pair truly not
     cross?
3. **Shared edge only.** At a vertex shared alone, the quadrant would throw away the wedge.
   - Check that the code presents the quadrant only where an edge of the corner is shared, and
     that the control `contact9_side_codes::a_near_coincident_pair_at_a_corner_refuses_typed` is
     unchanged.
   - Build a near-coincident vertex pair with one edge shared and the other not. What happens?
4. **The decide.** Convex and acute, by four edge cross/dot leans at `SELF_INTERSECTION_CORNER`.
   - Is each decided past the band, strictly?
   - What does a corner in band (nearly 0°, nearly 90°, nearly straight) return, and is that
     sound?
   - What does a reflex corner return?
5. **The three cancellations.**
   - Is `u1 + u2` gone from every path that reads an acute corner?
   - Is the oblique solve gone where it cancels?
   - Is the sine now across the zero side? Check this term by term at angles 1e-2 to 1e-8, both
     signs.
6. **The moved row.** `a_spike_or_a_slit_within_the_band_is_not_cut` at ε 1e-12: the spike is now
   cut, and the slit still refuses.
   - Is cutting the spike right?
   - Was the old leg pinning a sound refusal or the cancellation?
   - Is the new assertion as strong as the old one?
7. **Rows and mutants.**
   - Re-run the 6 mutants at their use sites, singly and in pairs.
   - Add a mutant that presents the quadrant with its zero on the wrong side, or its extents from
     the cell's hull in the oblique frame. Does a row red it?
   - Do the rows assert extents, or only that something certifies?
8. **Nothing certifies that should not.**
   - Re-tally the census door yourself from the lane's files (Crosses byte-identical, no ask
     moves to a refusal), and explain every ask that moves.
   - Re-run the 7 witnesses with the gate on: 5 green, and 2 at the P2 shape.
   - Run `presentation_rows`, `margin_rows`, `contact9_side_codes`, `sliver_shell_role` and
     `winding_rows`.
9. **The filed P3 rows** (the near-slit reflex ray, and the strip's-end `corner` oblique frame).
   Is each a real gap this unit leaves? Does each carry enough for a cold lane? Does either hide a
   case this unit should have closed?
10. **The texts.** The argument must be stated once at the site, findable by a stranger, and say
    what the code does. The same goes for the row and the body.
11. **CI on the frozen head.** Main's known reds are not the PR's. Any other red is.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-acute-corner-quadrant-<a|b>`, as your dispatch names it. Never
  merge that branch.
- Use the dev profile, and a private `CARGO_TARGET_DIR` and scratch directory outside the worktree.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or
  tests, and never end your turn while one is unfinished. Run any job over 600 s
  `setsid`-detached, then poll it in the foreground.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no
  Co-Authored-By trailer. No other email or personal identifier goes anywhere. Do not name your
  model.
- Commit and push your report before you send it.

**Report**, in at most 120 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/acute-corner-quadrant.md` on your branch, push, and send the orchestrator the
commit via send_message to `@parent`. End your turn there.
