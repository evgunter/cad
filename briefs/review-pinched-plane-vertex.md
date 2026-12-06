# EMBEDCORNER: review of the pinched plane vertex (PR 8651; dual FULL review; you are one of two)

Branch `embedcorner/pinched-plane-vertex`. **Your dispatch names the frozen head.** Its base is main.

- **The unit:** `work/embedcorner/a-plane-face-pinched-at-a-vertex-by-four-line-edges-is-local-at-every-depth.md`
  (P1). EMBEDCHART traced it and handed it to us. A plane face whose loop passes a vertex twice
  has four line edges there. `present_plane` reads one, two or three line edges, so every cell
  holding the vertex read `Local`, and the pair split to the depth floor.
- **The change:**
  - It adds `Presentation::Sectors(Vec<Presented>)`, whose every consumer goes through `pieces()`.
  - `present_plane`'s final arm reads a cell holding one vertex with exactly 4 line edges as the
    loop's two visits there, from `Boundary::outer`, each through the existing two-line corner
    `pieces(arrive, leave, v)`.
  - More than 4 line edges, no walk, or a walk that is not two visits, refuses `Structural`.
    Otherwise it is `Local`, as before.
  - The argument is at the site.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full: the second half of this review.
- `briefs/pinched-plane-vertex.md` on `origin/embedcorner/briefs`, the implementer brief. Treat it
  as a hypothesis about the tree.
- The PR body and the unit's row.
- EMBEDCHART's trace on `origin/embedchart/departure-planar-edge-measure`.
- The diff: `git diff $(git merge-base origin/main <head>)...<head>`.
- In full: `present_plane`, `Presentation` and every match on it, `pieces()`, the two-line corner,
  and `Boundary::outer`. Also read the curved twin `curved_walls`, and the readers of a
  `Structural` refusal (`end_exit`, `stuck`, `unsigned_against`, `stuck_together`,
  `needs_smaller`, the pose fallback).
- Note: PR 8644 (`embedcorner/acute-corner-quadrant`, under review in parallel) changes `pieces`'
  two-line corner. Review this PR against main. Then say whether anything here depends on the
  corner reading that 8644 replaces.

**Why dual FULL.** It adds a presentation variant that every pair-level reader consumes. If the
sectors do not cover the face's part of the cell, or a reader handles `Sectors` differently from
the pieces it holds, a crossing certifies. A new `Structural` can also starve a downstream door
(the class "a relaxed refusal guarding a downstream door", 2026-12-04).

Falsify each claim, by execution where you can (constructed cells, probes, mutants). Mark each
HOLDS, FALSIFIED or UNSURE, with evidence and a confidence.

1. **Coverage.** The two visits' corners together cover the face's part of the cell.
   - Check the case where the cell does not hold the whole neighbourhood: an edge's far end inside
     the cell, or a third edge or vertex of the face inside it. Does the arm still apply only
     where exactly the four edges and one vertex are in the cell?
   - Check a sector that is reflex, or nearly straight.
   - What if the two visits' sectors overlap? Can a loop pass a vertex twice with its sectors
     overlapping in a valid face?
2. **The visits.**
   - Are they read from `Boundary::outer` correctly, with arrive and leave in loop order for each
     visit and the orientation right?
   - What about a face with inner loops (rings), where the vertex lies on an inner loop, or one
     visit is on the outer loop and one on an inner?
   - A reversed face (orientation flipped)?
3. **Every consumer of `Sectors`.** List every match on `Presentation`, and every reader that
   takes a presentation without `pieces()`. Does each treat `Sectors` as the union of its pieces,
   with the pair read under every piece pair? Check that no reader:
   - reads only the first piece;
   - reads a bounding box, hull or extent built across the pieces;
   - treats a `Sectors` presentation as a single convex piece.
4. **The `Structural` typing.**
   - Is each new `Structural` a fact of the face, never a depth artefact?
   - Check every reader the lane names, and the carrier arm on smaller partner cells, which runs
     before the stuck check. Is there any door that relied on `Local` and now refuses where it
     read before? Build one if you can.
   - The census shows no move. Is the census able to see such a case?
5. **The witness.** With the gate on, `vertex_on_edge_records::a_split_at_the_crossing_records_its_vertex_on_the_other_edge`'s
   `slab (0.3, 0.7)` certifies. Is the body truly embedded there? Re-run it, and the later
   `slab (0.5, 0.6)` stop at `SelfContactUnread` (EMBEDGATE's interim).
6. **Rows and mutants.**
   - Re-run M1 to M5 at their use sites, singly and in pairs.
   - Add a mutant that reads `Sectors` as its first piece only, or as one piece over the hull.
     Does a row red it?
   - The crossing controls (one rim shared, the vertex alone, a coplanar face on the second
     sector) must refuse. Build one more crossing that the sectors' union admits, if any can be
     built.
   - No reflex sector is in a certification row. Build a certifying pair with a reflex sector if
     a valid face allows one; if none does, say why.
7. **Nothing certifies that should not.**
   - Re-tally the census door yourself from the lane's files: byte-identical, receipts included.
   - Run `presentation_rows`, `margin_rows` and `winding_rows`.
8. **The blind spot.** A chart face (`present_chart`) pinched by four coordinate-line edges is
   untraced. Is it reachable? What does it return today: `Local` to the depth floor, or something
   worse? The orchestrator files the row; say what it must carry.
9. **The texts.** The argument at the site, the row and the body must say what the code does.
10. **CI on the frozen head.** Main's known reds are not the PR's. Any other red is.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-pinched-plane-vertex-<a|b>`, as your dispatch names it. Never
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

Commit it as `review/pinched-plane-vertex.md` on your branch, push, and send the orchestrator the
commit via send_message to `@parent`. End your turn there.
