# EMBEDCORNER: lens-second-order (implementer brief)

**Branch:** `embedcorner/lens-second-order`.
- Stack it on `origin/embedcorner/second-order-arm` (PR 8142). That PR is approved with fixes and
  is in a text-and-rows fix pass.
- Open your PR with base `embedcorner/second-order-arm`.
- Bring the base in by merging, never by rebasing, each time it moves.
- Retarget to main once 8142 lands.

**Common terms:** `briefs/wave2-common.md` is binding. This brief replaces its base clause.

**Review tier: dual (two Opus).** This is a new second-order reading, at a corner no reading
reaches today. A wrong reading here certifies a self-intersection.

**Unit:** `work/embedcorner/a-lens-whose-two-edges-meet-tangent-at-both-ends-is-read-by-no-corner.md`
(P0, M). It is filed on 8142's branch. Read it whole: "What a fix needs" is the sketch.
- A plane face's lens is two edges meeting tangent at both ends, with both vertices in one cell.
  The case is a plane touching a bore's rim.
- `corner_of` returns `None` there, so `departure` refuses. Since 8097 the refusal is typed
  `Uncertified { Vertex(v), SecondOrder }`.

**Read first:**
- 8142's PR body and its three reviews:
  - `review/second-order-arm.md` on `origin/embedcorner/review-second-order-arm-a` and `-b`;
  - `review/second-order-arm-delta.md` on `origin/embedcorner/review-second-order-arm-delta`.
- The arm's vertex half: `tied_apart`, `tied_side`, `tied_parted` and `side_on`. Read it through
  `parts` at the tie's arm. Your reading is one more case of it, not a second arm. Reuse its
  pieces.
- The spike, `measure/second-order-spike.md` on `origin/embedcorner/second-order-spike`. Its five
  pitfalls are binding (repeated in `briefs/second-order-arm.md`). The second matters most
  here: the hull of the rim circle's parameters in the cell encloses `|C′|²` down to zero. Take
  the piece leaving each vertex separately.
- `work/embedcorner/log.md` on `origin/embedcorner/orchestrator`, the 2026-12-04 entries.
  - **The composed rule.** The interim exit refuses at once only where the arm itself refuses at
    once. Everything else splits.
  - **The cost.** Under the composed rule, 8142's delta review measured the bore-rim lens
    splitting 1536–1815 times per pose before it refuses `{Edge(6v1), Departure}`. Your reading
    is what ends that walk.

**The reading** (the row's sketch):
- Read the lens at one of its ends.
- Decide the other edge onto the read edge's face side at second order. Use its height over the
  read curve's graph, `H″ = b_O″ − g″·a_O′² − g′·a_O″`, decided toward the face and levered at
  the tie's arm, never the cell's.
- Do this at each vertex, each one's leaving piece taken separately.
- The direction, the run and the in-band refusal come from tier 3's `TiedVertex` fact. They do
  not come from the edges or the cell (pitfalls 1, 4, 5).
- Then say what the lens's interior needs beyond its two ends. A lens is two pieces, one leaving
  each vertex, with a middle between them. Either:
  - show that reading both ends covers the middle (both edges lie in R, and every later piece
    misses R, `HORN_PIECES`); or
  - read the middle as an ordinary first-order pair.
  Say which, and why it is sound.

**Witnesses** (the row's Evidence):
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`;
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_at_its_seam_splits_alike_under_either_normal`;
- the bore-rim lens that 8142's delta review measured. Its probes are in
  `review/second-order-arm-delta-probes/` on the delta probe branch.

Confirm first, on the arm's head, that these refusals are the lens (the row says they were read
off the parent row's trace, not re-traced).

**Measure** with the census door on `embedcorner/lens-second-order-measure`, porting 8142's
harness from `embedcorner/second-order-arm-measure`:
- every witness, before and after;
- the tour walk;
- the census-door set 8142 used, so the result is comparable with its 2841/97/233.

List every move. Valid bodies should move from refused to `Embedded`, and nothing should move
from `Crosses`. Build a near miss for each witness: curvatures one band apart, both ways, and a
lens whose two ends part opposite ways. The reading must refuse or certify by the true sign.

**Guards to pin**, each with a mutant and a red row:
- the sign decided apart, toward the face;
- the lever taken from the tie's arm, not the cell's;
- the piece leaving each vertex taken, not the hull;
- both ends read, not one;
- the middle, by whichever argument you take;
- the direction taken from the fact.

Where one guard is subsumed by another, so that no row can red it alone, run the mutants in
pairs as well as singly. 8159 found two guards that each covered the other. Disclose the cover
in the code's doc beside the guard, naming the pair that reds.

**Composition.** Your reading sits among `first_order`'s separators, before the composed exit,
as 8142's arm does.
- Check that the exit's shape and its unreachability (8142's delta review, MINOR-1) are
  unchanged.
- If your reading lets a tie reach the exit, the disclosure there becomes false. Say so.

**Main's known reds** are not yours. Show each on main:
- the cone-legs row;
- `recourse_roster`;
- `offer_rows`;
- `square_search` (intermittent);
- the two slow-set rows routed to EMBEDCONE and EMBEDCHART (`a_cone_cut_out_through_its_base_…`,
  `a_nodes_corners_hold_and_its_lens_refuses`);
- the timing bar on `a_cylinder_resting_on_a_box_top…`.

The slow row `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`
(`TiedVertexUnread HigherOrder`) is red on main and is being filed by 8142's lane. Say whether
your reading touches it.

**If a genuine design question surfaces** (two defensible answers that change what is
certified), finish what is unambiguous and report it. Do not decide it.
