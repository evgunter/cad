# EMBEDCORNER: two-shared-arcs (implementer brief)

- **Branch:** `embedcorner/two-shared-arcs`.
  - Stack it on `origin/embedcorner/lens-second-order` (PR 8188). 8188 is approved with fixes
    and is in a rows-and-docs fix pass.
  - Base your PR on `embedcorner/lens-second-order`.
  - Bring the base in by merging, never by rebasing, as it moves. Retarget to main once 8188
    lands.
- **Common terms:** `briefs/wave2-common.md` is binding. This brief supersedes its base clause.
- **Review tier: dual (two Opus).** This is a new corner reading. A wrong one certifies a
  self-intersection.

**Unit:** `work/embedcorner/two-faces-sharing-both-arcs-of-a-conic-through-a-touch-vertex-refuse-structural-at-once.md`
(P1, M). It was filed on 8188's branch. Read it whole.
- Two faces share both arcs of one conic, between a touch vertex P and a seam vertex S′.
- `corner_of` returns `None` when both walls are shared, so the pair refuses `Structural` at
  once.
- Sketch: read the conic through both vertices as one curve, using the conic reading over the
  whole conic (`through_of`'s centred span). The shared cell is both arcs.

**Read first:**
- 8188's PR body and its two reviews: `review/lens-second-order.md` on
  `origin/embedcorner/review-lens-second-order-a` and `-b`.
- `Reading::Conic`, `through_of`, `corner_of`'s `near_edges` arm, and 8097's `lens` naming.
- `work/embedcorner/log.md`, the 2026-12-04 entries. Three classes there bind you:
  - **8159: guards that cover for each other.** Run the mutants in pairs as well as singly.
  - **8188: a guard credited to a row that only receives the value as a parameter.** Apply
    each guard's mutant where the guard is used, through the real selections, not only in a
    pure core.
  - **8142: an exit no body reaches.** Disclose such an exit beside it.

**What to settle:**
- **The joins must be smooth.** The two arcs continue one conic at both P and S′, G1 to the
  band. Check that before reading them as one curve, and refuse where it fails.
- **Each face's side of the curve.** The two faces lie on opposite sides of the shared conic.
  That side is what parts them. Say where it comes from: the faces' loop orders, not the cell.
- **The touch point is two vertex keys at one point** (5v3, 6v3). The readings that need
  exactly one shared vertex skip such a pair: `one_shared_vertex`, `vertex_alone`, `tied_apart`
  and `graph_of`. Say whether any of them now applies, or why none needs to.

**Witnesses:**
- `split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`:
  24 asks refuse after 6 discharges.
- `a_tied_vertex_is_kept_as_a_fact::a_solid_holding_a_tied_vertex_is_read_at_second_order`:
  its half 0 is pinned refusing, so re-pin it.

**Measure** through the census door (8188's harness on `embedcorner/lens-second-order-measure`,
ported to `embedcorner/two-shared-arcs-measure`):
- the witnesses;
- the 90-test census (2887/97/187 at 8188);
- the tour walk.

List every move. Nothing may move from `Crosses` or from a pinned refusal. Build near misses:
- arcs of two conics one band apart at a join (not G1);
- a pair whose two faces lie on the same side of the curve.

**Guards to pin**, each with a mutant and a red row:
- G1 at both joins;
- each face's side;
- both arcs shared, not one;
- the conic read over its whole span.

**Main's known reds** are not yours. Show each on main:
- the cone-legs row;
- `offer_rows`;
- `square_search` (intermittent);
- the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
- the timing bar on `a_cylinder_resting_on_a_box_top…`;
- `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent` and
  `a_rim_near_a_node_answers_alike_in_either_operand_order` (P1s, their own lanes).

**If a genuine design question surfaces** (two defensible answers that change what is
certified), finish what is unambiguous and report it. Do not decide it.
