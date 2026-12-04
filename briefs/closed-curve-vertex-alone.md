# EMBEDCORNER: closed-curve-vertex-alone (implementer brief)

- **Branch:** `embedcorner/closed-curve-vertex-alone`.
  - Stack it on `origin/embedcorner/lens-second-order` (PR 8188). That PR is approved with
    fixes and is in a rows-and-docs fix pass.
  - Base your PR on `embedcorner/lens-second-order`.
  - Bring the base in by merging as it moves, never by rebasing.
  - Retarget to main once 8188 lands.
- **Common terms:** `briefs/wave2-common.md` is binding. This brief supersedes its base clause.
- **Review tier: dual (two Opus).** This is a new corner reading, and a wrong one certifies a
  self-intersection.
- **Sibling lane, live:** `embedcorner/two-shared-arcs`, on the same bodies and the same file.
  - Keep your changes to `corner_of` and the vertex-alone readings separable from its changes.
  - Whichever of you lands second merges the other.

**Unit:** `work/embedcorner/a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner.md`
(P1, M). It is filed on 8188's branch. Read it whole.
- A closed edge's one vertex is touched alone by another face: a plane touching a bore's rim at
  its seam.
- The pair is the wall and the touching segment. It refuses `Vertex(P) Departure` after 260
  discharges.
- `corner_of` makes no corner of a closed edge, because `re.ends[0] == re.ends[1]`.
- Sketch:
  - read the closed curve through its own vertex by its closed form, the join's reading in
    `present_curved`;
  - make the seam line the corner's other wall;
  - read it as `present_vertex_corner` reads a line and a curve.

**Read first:**
- 8188's PR body and its two reviews: `review/lens-second-order.md` on
  `origin/embedcorner/review-lens-second-order-a` and `-b`.
- `present_vertex_corner`, `present_curved`'s join, and `corner_of`'s closed-edge refusal.
- `work/embedcorner/log.md`, the 2026-12-04 entries. Three classes there bind you:
  - **8159: guards that cover for each other.** Run the mutants in pairs as well as singly.
  - **8188: a guard credited to a row that receives its value as a parameter.** Apply each
    mutant where the guard is used, not in a pure core.
  - **8142: an exit no body reaches.** If one turns up, disclose it beside the exit.

**What to settle:**
- **The closed curve's join at its own vertex.** It is smooth (G1) to the band, or the reading
  refuses.
- **The seam line.** It ends at P. It is a wall beside the curve, read strictly off the curve by
  the wall test, over the one domain hull_of(R, cell) that 8126 and 8159 set.
- **The touching face's corner at P.** It is `Zero::Point`, or a `Pair` of them. Say what reads
  the pair after presentation: first order, or 8142's arm at a tied vertex.
- **The touch point is two vertex keys at one point** (5v3, 6v3). Say how a vertex-alone
  reading handles a cell holding both.

**Witnesses:**
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`:
  8 asks, `Vertex(6v3)`.
- `…_at_its_seam_…`: 4 asks, `Vertex(2v1)`.

**Measure** through the census door. Port 8188's harness from
`embedcorner/lens-second-order-measure` to `embedcorner/closed-curve-vertex-alone-measure`.
Run:
- the witnesses;
- the 90-test census (2887/97/187 at 8188);
- the tour walk.

List every move. Nothing may move from `Crosses` or from a pinned refusal. Build near misses:
- a closed curve whose join is not G1 by one band;
- a seam line touching the curve one ulp each side.

**Guards to pin**, each with a mutant and a red row:
- the join's G1;
- the strict wall test on the seam line;
- the closed form over the whole curve, not one arc;
- the one domain.

**Main's known reds** are not yours. Show each one on main:
- the cone-legs row;
- `offer_rows`;
- `square_search` (intermittent);
- the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
- the timing bar on `a_cylinder_resting_on_a_box_top…`;
- the two P1 slow rows that have their own lanes.

**If a genuine design question surfaces** (two defensible answers that change what is
certified), finish what is unambiguous and report it. Do not decide it.
