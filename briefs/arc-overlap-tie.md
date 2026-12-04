# EMBEDCORNER: arc-overlap-tie (implementer brief)

- **Branch:** `embedcorner/arc-overlap-tie`, from `origin/main` once PR 8142 has landed. Your
  dispatch names the commit.
- **Common terms:** `briefs/wave2-common.md` is binding. This branch point supersedes its base
  clause.
- **Review tier: single FULL.** It changes what tier 3 admits. A coincident pair let past
  `settle` must then be read by tier 3′, or nothing checks it.

**Unit:** `work/embedcorner/a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses.md`
(P1). Read it whole.
- The slow row `a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`
  has been red on main since 8097.
- Tier 3's `settle` (`crates/topo/src/tied_vertex.rs:~303`) refuses two coincident curved sides
  `HigherOrder`, because the census has no arc–arc overlap lane. Two coincident straight sides
  pass (`StraightPair`) because `census::ee_collinear_lane` reads them at tier 3′.

**Ruled (orchestrator, 2026-12-04): the row's option 1.**
- Give the census an arc–arc overlap lane, the curved analogue of `ee_collinear_lane`. With it:
  - two coincident curved sides settle as two straight ones do;
  - the union reaches the tier 3′ finding the row pins (`UnrecordedContact { EdgeEdgeOverlap }`,
    the heldrecords row `a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair`).
- **Why this is not a question for Ev:** both options refuse the union, so neither changes what
  is certified. Option 1 keeps the row's claim and the test's doc.
- Option 2 (re-pin the row to today's refusal) is the fallback, only if the lane turns out to
  need a design call. Then finish what is unambiguous and report the call. Do not decide it.

**The soundness condition.** `settle` may pass a curved pair only where the new census lane
reads that pair at tier 3′. The two must be gated by one predicate, not two that can drift:
the same "coincident to the band" test, in one home. A pair `settle` passes and the lane does
not read is a tie nothing checks.

**Read first:**
- `census::ee_collinear_lane` and its row
  `census::records_by_carrier::an_overlap_with_one_shared_bound_is_owed_its_edge_edge_record`.
- `tied_vertex::settle` and `Settled::StraightPair`.
- The heldrecords row named above. Read its owning program's log before you touch its
  territory, and leave a dated note on that program's log in your PR.
- 8097's reviews (`review/tied-vertex*.md` on `origin/embedcorner/review-tied-vertex*`): why
  `HigherOrder` refuses.

**Witness:** the slow row itself. It is in the slow set, so name it in your PR body so that CI
runs it.

**Find** the other bodies where two coincident arcs meet at a vertex: rims shared along an arc,
coaxial cylinders' circle edges, a hole's loop on a boss's rim. Run each through tier 3 and
tier 3′ before and after. List every move.

**Guards to pin**, each with a mutant and a red row:
- `settle` passes only what the lane reads (mutant: `settle` passes every curved
  `HigherOrder`);
- the lane's coincidence test, one ulp each side of the band;
- arcs on one carrier but disjoint, touching only at the vertex: not an overlap;
- two circles of equal radius on different carriers, tangent at the vertex: not coincident, so
  `HigherOrder` still refuses.

Run the mutants in pairs as well as singly (8159).

**Main's known reds** are not yours. Show each on main:
- the cone-legs row;
- `offer_rows`;
- `square_search` (intermittent);
- the two slow-set rows routed to EMBEDCONE and EMBEDCHART;
- the timing bar on `a_cylinder_resting_on_a_box_top…`.
