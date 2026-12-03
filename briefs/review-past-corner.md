# EMBEDCORNER — review of PR 8075, past-corner (dual review: you are one of two)

PR 8075, branch `embedcorner/past-corner`, **frozen head `333e53eb0f`**,
base main. Unit:
`work/embedcorner/a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns.md`.
Another reviewer reads the same head with this brief; you do not see
each other's work. Read `docs/prompts/reviewer-style-lane.md` in full
(its output section is owed), the PR body (the record), the diff
(`git diff origin/main...333e53eb0f`) and the measurements on
`origin/embedcorner/past-corner-measure` (`measure/past-corner/README.md`).

**Why dual.** The row's premise did not hold (the arc is ~0.1 m from the
cells; what held it "near" was a conic's cover-only floor), so the fix
moved out of the embedding presentations into
`splitting::containment::arc_distance_floor`: a conic arc's floor now
falls back to the arc's pieces wherever its cover does not clear. That
floor has three readers that move together — `Local::of` (via
`Ball::clear_of_arc_as`), `cell_region`'s boundary-free step, and the
**boolean's touch gate** (`carrier_touch`, `arc_clear_of_ball`). A
wrong "clear" there certifies a crossing in the embedding question or
lets a boolean miss a touch. Assume it can be wrong in a way its rows do
not see.

Falsify, by execution where you can; HOLDS / FALSIFIED / UNSURE with
evidence:

1. **The piece walk is a sound floor** (`ArcPieces::clear`): a piece
   lies within `sup|c′|·half-width` of its middle, so `|q−m| − ℓ` floors
   its distance; a piece settles only when that floor is decided
   Positive at the band against the ball's radius; the arc is clear only
   when every piece settles; budget exhausted or a middle not clear →
   not clear. Check `sup|c′|` is a true bound over each piece for every
   conic kind (circle, ellipse, parabola, hyperbola arcs; long and
   short; near a hyperbola's vertex), and for a conic on a curved
   carrier's chart where the arc is a chart image.
2. **The cover-first order cannot clear what the pieces would not**:
   the cover clearing is still accepted alone; the pieces are read only
   where it does not. Try a ball the cover clears wrongly — if the old
   cover-only test could say "clear" falsely anywhere, that was already
   a bug; say so either way.
3. **Each of the three readers needs exactly "the ball's patch meets no
   point of the arc"** and is sound with the wider "clear": the
   embedding presentations (a cylinder cell in a conic's annulus away
   from the arc now presented without the arc as a wall — EMBEDCHART's
   coupling note), `cell_region` (placing a cell off its face), and the
   boolean touch gate (what does the gate conclude from "clear", and can
   a boolean now skip a real touch?). Run the boolean suites that
   exercise `carrier_touch` with conic arcs and say which.
4. **The two surviving mutants** (M2: budget exhaustion read as clear;
   M4: an in-band gap read as clear in `Ball::clear_as`) are argued as
   safe; test the arguments. Build a conic and ball that exhaust the
   budget within the band if you can.
5. **Nothing certifies that should not**: no `Crosses` or pinned
   refusal moves to `Embedded` (suite negatives, the tour's benches);
   the census-door and tour moves the PR reports reproduce; the new body
   row (`a_brick_through_a_steep_elliptic_end_is_embedded_in_every_pose`,
   slow set) holds at both scalars.
6. **The changes on other programs' ground**: the added assertion in
   `ruled_region_rows::a_cones_circle_legs…` (GREEN's red row) states
   what its doc claims and changes no pin; the `nextest.toml` and
   `band_planar_oblique_fillet.rs` entries.
7. **CI** on the frozen head: kernel red only on the cone-legs row
   (tracked under `work/green/`). The lane reports seven slow-set topo
   rows red locally with and without its change (main's): spot-check
   one on main.

Mechanics as in `briefs/review-short-other-edge.md`; probes on
`embedcorner/review-past-corner-<a|b>` (never merged). Report ≤150
lines: verdict, per claim, MAJOR / MINOR / NOTE (MAJOR marked
DEMONSTRATED or BY-INSPECTION), `## Style`. Commit as
`review/past-corner.md` on your branch and push. Do not name your model.
