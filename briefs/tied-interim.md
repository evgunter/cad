# EMBEDCORNER: tied-interim (implementer brief)

**Branch:** `embedcorner/tied-interim`.
- It stacks on `origin/embedcorner/tied-vertex` (PR 8097, approved, landing soon).
- Branch from that branch's tip and open your PR with base `embedcorner/tied-vertex`.
- Merge it, never rebase, as it moves.
- Once 8097 lands, retarget to main:
  `gh api -X PATCH repos/evgunter/cad/pulls/<n> -f base=main`.

**Common terms:** `briefs/wave2-common.md` is binding, except its base clause, which this
brief supersedes.

**Review tier: single FULL.** The change is a typed refusal that reads a kept fact. It is
fail-closed by construction. The claims to falsify are that it fires exactly on the cells
that hold a decided tie, and that it moves nothing certified.

**Unit:** `work/embedcorner/a-cell-holding-a-tied-vertex-refuses-second-order-at-once.md` (P0, M).
- Decided by Ev on PR 8059. Read DESIGN.md's `[topology.tiers]` tied-vertex sentence.
- Read the parent row `a-tangent-contact-of-two-boundary-edges-at-a-vertex-is-read-at-no-depth`
  in full, its spike section included.

**What to build.** Until the second-order arm lands, a cell holding a tied vertex that tier 3
decided refuses at once with `Uncertified { shared: Vertex(v), arm: SecondOrder }`, the way an
`EdgeClass::End` edge does today (`clearance.rs`, the `SecondOrder` arm near :2470). Today it
walks every cell holding the vertex down to depth 40 and refuses there unnamed.
- **Read the tie from the verdict:** `Geometric::facts().ties(v)`, the `TiedVertex` fact
  PR 8097 keeps. The question decides none of it: no first- or second-order reading here.
- **Coincident lines are not a decided tie.** `settle`'s coincident-line exception keeps no
  horn and is read by the census. Say from 8097's code what fact, if any, they keep. Make
  sure the interim neither refuses them nor reads them as embedded by mistake.
- **Where exactly the refusal fires:** at depth 0, or at the first cell holding the vertex.
  Pick the earliest point where "this cell holds v" is decided soundly, and argue it in the
  PR body. A cell that merely might hold v at its enclosure must not refuse a body whose
  tie lies elsewhere. If that sends the refusal deeper, say so.
- **Name the vertex in the refusal.** The `Uncertified` payload already carries `shared`.

**Witnesses:**
- the horn and lens rows on the parent row;
- the plane-tangent-to-a-hole witness on
  `a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local`;
- the spike's VC/VS bodies (`measure/second-order-spike.md` on
  `origin/embedcorner/second-order-spike`).

Each must refuse typed, naming its vertex, at depth 0 or at the first cell holding it.
Measure the time saved against main's walk to depth 40.

**What must hold:**
- No census-door verdict moves to `Embedded`.
- Every verdict that moves goes from an untyped `Local`/`Structural` refusal to
  `Uncertified{SecondOrder}`. List every such move.
- A body with no decided tie moves nothing. Show it on the tour walk and on the census door.

**Guards to pin, each with a mutant and a red row:**
- the refusal fires on a decided tie;
- it does not fire on a cell that does not hold the vertex;
- it does not fire on coincident lines;
- it names the right vertex.

**Main's known reds** are not yours: show them on main and carry on.
- the cone-legs row (`work/green/`);
- `recourse_roster`, which stops first on `containment_test_gap`;
- `offer_rows::every_offered_tolerance_passes_just_below_it`;
- `square_search::the_square_wall_arm_agrees_with_the_traced_section`, which is intermittent;
- `geom-core flagged_census`, which runs only if you touch `geom-core`.
