# EMBEDCORNER: zero-through (implementer brief)

- **Branch:** `embedcorner/zero-through`, from `origin/main` once PR 8142 (second-order-arm) has
  landed. Your dispatch names the commit.
- **Common terms:** `briefs/wave2-common.md` is binding. This branch point supersedes its base
  clause.
- **Review tier: dual (two Opus).** This extends E7's second-order certificate to a new
  presentation. A wrong reading certifies a self-intersection.

**Unit:** `work/embedcorner/a-vertex-shared-alone-presented-through-the-vertex-is-not-read-at-second-order.md`
(P1, M). Read it whole. Its "What a fix needs" is the sketch.
- `tied_side` reads a face at a tied vertex only where the face is presented with its corner
  there (`Zero::Point`).
- A face presented by a side running through the vertex (`Zero::Through`, on a line or circle
  edge) is left undecided. The pair splits to the floor.

**Read first:**
- 8142's PR body and its three reviews:
  - `review/second-order-arm.md` on `origin/embedcorner/review-second-order-arm-a` and `-b`;
  - `review/second-order-arm-delta.md` on `origin/embedcorner/review-second-order-arm-delta`.
- The vertex half: `tied_apart`, `tied_side`, `tied_parted`, `side_on`, and `parts` at the tie's
  arm. Your reading is one more case of `tied_side`, not a second arm.
- The spike's five pitfalls (`briefs/second-order-arm.md`). They are binding.
- `work/embedcorner/log.md`, the 2026-12-04 entries. Two classes there bind you:
  - **8159's pair-covering guards.** Run mutants in pairs as well as singly, and disclose any
    subsumption beside the guard, naming the pair.
  - **8142's unreachable exit.** Say whether your reading changes it.

**The reading.** The side's image passes through the vertex.
- Read the two tied side-curves on **both** sides of it:
  - their slopes at the vertex's place on the side;
  - the second-derivative difference over each side, decided toward tier 3's side.
- Lever at the tie's arm, never the cell's.
- Take each half's piece separately. Never enclose the hull across the vertex: it spans both
  halves, so it encloses a sign change at the vertex.
- Both halves must part. If one half parts and the other does not decide, the pair is not read.
- Say what the reading needs where the through-side is a circle edge, against where it is a line.

**Witnesses** (the row's Evidence): `a_closed_conic_in_the_partners_face::a_boss_over_a_hole_by_pose`.
- The pairs: `4v1`×`12v1` at `8v1`; `3v1`×`8v3` and `3v1`×`9v3` at `11v1`/`5v1`.
- 56 of its door asks still refuse after 8142. Report how many move, and why the rest stay.

**Measure** with 8142's census-door harness (`embedcorner/second-order-arm-measure`), ported
to `embedcorner/zero-through-measure`:
- the witness;
- 8142's census set (2841/97/233 at its head);
- the tour walk.

List every move. Nothing may move from `Crosses` or from a pinned refusal. Build a near miss for
each shape: curvatures one band apart, both ways, on each half separately.

**Guards to pin**, each with a mutant and a red row:
- both halves read, not one;
- each half's piece, not the hull across the vertex;
- the tie's arm as the lever;
- the direction from the fact;
- the sign decided toward the face on each half.

**Main's known reds** are not yours. Show each on main:
- the cone-legs row;
- `offer_rows`;
- `square_search` (intermittent);
- the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
- the timing bar on `a_cylinder_resting_on_a_box_top…`;
- `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent` (P1, its own lane).

**If a genuine design question surfaces** (two defensible answers that change what is
certified), finish what is unambiguous and report it. Do not decide it.
